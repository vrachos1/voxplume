import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { commands, type Update } from "@/bindings";

/** The newer version waiting to be installed, if one was found. */
export const useUpdate = (): Update | null => {
  const [update, setUpdate] = useState<Update | null>(null);

  useEffect(() => {
    commands.foundUpdate().then(setUpdate);
    const stop = listen<Update | null>("update-found", (event) =>
      setUpdate(event.payload),
    );
    return () => {
      stop.then((off) => off());
    };
  }, []);

  return update;
};
