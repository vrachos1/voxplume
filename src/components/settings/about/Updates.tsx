/* eslint-disable i18next/no-literal-string -- not yet translated */
// New versions: look for one, install it, and choose how automatic that is.

import React, { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import { commands } from "@/bindings";
import { useSettings } from "../../../hooks/useSettings";
import { useUpdate } from "../../../hooks/useUpdate";
import { Button } from "../../ui/Button";
import { SettingsGroup } from "../../ui/SettingsGroup";
import { ToggleRow } from "../../ui/ToggleRow";

const RELEASES = "https://github.com/vrachos1/voxplume/releases";

export const Updates: React.FC = () => {
  const { getSetting, updateSetting, updateChecksLocked } = useSettings();
  const found = useUpdate();
  const [status, setStatus] = useState("");
  const [busy, setBusy] = useState(false);
  const checks = getSetting("update_checks_enabled") ?? true;
  const [store, setStore] = useState(false);
  useEffect(() => {
    commands.isStoreBuild().then(setStore);
  }, []);

  const check = async () => {
    setBusy(true);
    setStatus("Looking…");
    const result = await commands.checkForUpdate();
    setStatus(
      result.status === "error"
        ? "Could not look for updates. Check your connection."
        : result.data
          ? ""
          : "You have the newest version.",
    );
    setBusy(false);
  };

  const install = async () => {
    setBusy(true);
    setStatus("Downloading…");
    const stop = await listen<number>("update-progress", (e) =>
      setStatus(`Downloading ${e.payload}%`),
    );
    const result = await commands.installUpdate();
    stop();
    if (result.status === "error") setStatus(result.error);
    setBusy(false);
  };

  if (store) {
    return (
      <SettingsGroup title="Updates">
        <p className="py-[10px] text-[12.5px] text-ink-2">
          New versions arrive through the Microsoft Store.
        </p>
      </SettingsGroup>
    );
  }

  return (
    <SettingsGroup title="Updates">
      <div className="flex items-center justify-between gap-3 py-[10px]">
        <div>
          <b>{found ? `VoxPlume ${found.version} is ready` : "New versions"}</b>
          <span className="block text-[12.5px] text-ink-2" role="status">
            {status}
          </span>
        </div>
        {found ? (
          <Button size="sm" onClick={install} disabled={busy}>
            Install and restart
          </Button>
        ) : (
          <Button size="sm" variant="secondary" onClick={check} disabled={busy}>
            Check now
          </Button>
        )}
      </div>
      {found?.notes && (
        <p className="whitespace-pre-line py-[10px] text-[13px] text-ink-2">
          {found.notes}
        </p>
      )}
      <ToggleRow
        name="Check for new versions"
        about="Asks GitHub now and then whether a newer VoxPlume is out."
        on={!updateChecksLocked && checks}
        onChange={(on) => updateSetting("update_checks_enabled", on)}
      />
      {checks && (
        <ToggleRow
          name="Install them by itself"
          about="A new version is installed when VoxPlume starts."
          on={getSetting("auto_install_updates") ?? false}
          onChange={(on) => updateSetting("auto_install_updates", on)}
        />
      )}
      <p className="py-[10px] text-[12.5px] text-ink-2">
        Old installers and abandoned downloads are moved to the Recycle Bin by
        themselves. Models, recordings and settings stay.
      </p>
      <div className="flex justify-end gap-2 py-[10px]">
        <Button
          size="sm"
          variant="secondary"
          onClick={() => commands.openRecycleBin()}
        >
          Open Recycle Bin
        </Button>
        <Button size="sm" variant="secondary" onClick={() => openUrl(RELEASES)}>
          All versions
        </Button>
      </div>
    </SettingsGroup>
  );
};
