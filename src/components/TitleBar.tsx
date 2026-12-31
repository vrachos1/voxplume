import React, { useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Copy, Minus, Square, X } from "lucide-react";

const MINIMIZE = "Minimize";
const MAXIMIZE = "Maximize";
const RESTORE = "Restore";
const CLOSE = "Close";

const BUTTON =
  "grid h-full w-[46px] cursor-default place-items-center text-ink-2 hover:text-text";

/** The window's own top strip on Windows: drag it, or use the three buttons.
 *  It carries the menu's colour over the menu, so it reads as part of the app. */
export const TitleBar: React.FC<{ menu: boolean }> = ({ menu }) => {
  const [maximized, setMaximized] = useState(false);

  useEffect(() => {
    const window = getCurrentWindow();
    const read = () => window.isMaximized().then(setMaximized);
    read();
    const stop = window.onResized(read);
    return () => {
      stop.then((unlisten) => unlisten());
    };
  }, []);

  const window = getCurrentWindow();
  return (
    <div dir="ltr" className="flex h-8 shrink-0 select-none bg-background">
      {menu && (
        <div
          data-tauri-drag-region
          className="w-44 shrink-0 border-e border-line-strong bg-surface-2 min-[833px]:w-[220px]"
        />
      )}
      <div data-tauri-drag-region className="flex-1" />
      <button
        type="button"
        aria-label={MINIMIZE}
        className={`${BUTTON} hover:bg-surface-2`}
        onClick={() => window.minimize()}
      >
        <Minus size={15} strokeWidth={1.5} />
      </button>
      <button
        type="button"
        aria-label={maximized ? RESTORE : MAXIMIZE}
        className={`${BUTTON} hover:bg-surface-2`}
        onClick={() => window.toggleMaximize()}
      >
        {maximized ? (
          <Copy size={12} strokeWidth={1.5} />
        ) : (
          <Square size={12} strokeWidth={1.5} />
        )}
      </button>
      <button
        type="button"
        aria-label={CLOSE}
        className={`${BUTTON} hover:!bg-[#c42b1c] hover:!text-white`}
        onClick={() => window.close()}
      >
        <X size={16} strokeWidth={1.5} />
      </button>
    </div>
  );
};
