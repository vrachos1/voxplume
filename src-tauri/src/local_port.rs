//! Before any text is sent to a helper program on this PC: is it really the one
//! VoxPlume started that answers on that port?

/// The client for talking to a helper. It never keeps a connection: one opened
/// before `owned_by` was checked could lead to another program.
pub fn client(seconds: u64) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .pool_max_idle_per_host(0)
        .timeout(std::time::Duration::from_secs(seconds))
        .build()
        .map_err(|e| e.to_string())
}

/// True only when process `pid`, and no other, listens on 127.0.0.1:`port`.
#[cfg(target_os = "windows")]
pub fn owned_by(port: u16, pid: u32) -> bool {
    use windows::Win32::NetworkManagement::IpHelper::{
        GetExtendedTcpTable, MIB_TCPROW_OWNER_PID, MIB_TCPTABLE_OWNER_PID,
        TCP_TABLE_OWNER_PID_LISTENER,
    };
    use windows::Win32::Networking::WinSock::AF_INET;

    let mut size = 0u32;
    let ask = |buffer: Option<*mut core::ffi::c_void>, size: &mut u32| {
        // SAFETY: the buffer, when given, holds at least `size` bytes.
        unsafe {
            GetExtendedTcpTable(
                buffer,
                size,
                false,
                AF_INET.0 as u32,
                TCP_TABLE_OWNER_PID_LISTENER,
                0,
            )
        }
    };
    ask(None, &mut size);
    // Room to spare in case a program starts listening between the two calls.
    size += 4096;
    let mut buffer = vec![0u32; size as usize / 4 + 1];
    if ask(Some(buffer.as_mut_ptr().cast()), &mut size) != 0 {
        return false;
    }
    let table = buffer.as_ptr().cast::<MIB_TCPTABLE_OWNER_PID>();
    // SAFETY: Windows filled the table: a count, then that many rows, all
    // inside the buffer.
    let rows: &[MIB_TCPROW_OWNER_PID] = unsafe {
        std::slice::from_raw_parts((*table).table.as_ptr(), (*table).dwNumEntries as usize)
    };
    let loopback = u32::from_ne_bytes([127, 0, 0, 1]);
    let mut here = rows
        .iter()
        // The port is in network order in the low two bytes.
        .filter(|row| u16::from_be(row.dwLocalPort as u16) == port)
        .filter(|row| row.dwLocalAddr == loopback)
        .peekable();
    here.peek().is_some() && here.all(|row| row.dwOwningPid == pid)
}

#[cfg(not(target_os = "windows"))]
pub fn owned_by(_port: u16, _pid: u32) -> bool {
    false
}

#[cfg(all(test, target_os = "windows"))]
mod tests {
    use super::{client, owned_by};
    use std::io::{Read, Write};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    #[tokio::test]
    async fn every_request_to_a_helper_opens_a_new_connection() {
        let socket = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", socket.local_addr().unwrap());
        let connections = Arc::new(AtomicUsize::new(0));
        let counted = connections.clone();
        // A server that would gladly keep each connection open.
        std::thread::spawn(move || {
            for stream in socket.incoming().take(2) {
                let mut stream = stream.unwrap();
                counted.fetch_add(1, Ordering::SeqCst);
                std::thread::spawn(move || {
                    let mut request = [0; 1024];
                    while stream.read(&mut request).is_ok_and(|n| n > 0) {
                        let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n");
                    }
                });
            }
        });
        let client = client(5).unwrap();
        for _ in 0..2 {
            client
                .get(&url)
                .send()
                .await
                .unwrap()
                .bytes()
                .await
                .unwrap();
        }
        assert_eq!(connections.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn only_the_program_that_listens_is_trusted() {
        let socket = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = socket.local_addr().unwrap().port();
        assert!(owned_by(port, std::process::id()));
        assert!(!owned_by(port, std::process::id().wrapping_add(1)));
        drop(socket);
        assert!(!owned_by(port, std::process::id()));
    }
}
