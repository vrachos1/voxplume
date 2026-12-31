/* eslint-disable i18next/no-literal-string -- not yet translated */
import React, { useState, useEffect } from "react";
import { useTranslation } from "react-i18next";
import { getVersion } from "@tauri-apps/api/app";
import { SettingsGroup } from "../../ui/SettingsGroup";
import { AppDataDirectory } from "../AppDataDirectory";
import { Button } from "../../ui/Button";
import { FeatureList } from "../features/FeatureList";
import { Licences } from "./Licences";
import { LogDirectory } from "../debug";
import { Page } from "../../ui/Page";
import { Updates } from "./Updates";
import { WhatsNewModal } from "../../whats-new/WhatsNewModal";
import { findLatestReleaseNote } from "../../whats-new/releaseNotes";

export const AboutSettings: React.FC = () => {
  const { t } = useTranslation();
  const [version, setVersion] = useState("");
  const [news, setNews] = useState(false);
  const [all, setAll] = useState(false);
  const note = findLatestReleaseNote();

  useEffect(() => {
    getVersion()
      .then(setVersion)
      .catch((error) => console.error("Failed to get app version:", error));
  }, []);

  const row = (title: string, button: string, press: () => void) => (
    <div className="flex items-center justify-between gap-3 border-b border-line py-[10px]">
      <b>{title}</b>
      <Button size="sm" variant="secondary" onClick={press}>
        {button}
      </Button>
    </div>
  );

  return (
    <Page
      title={t("sidebar.about")}
      sub="Your words stay on this computer."
      end={
        <span className="font-display text-[24px] normal-case text-text">
          v{version}
        </span>
      }
    >
      <div className="mb-[18px]">
        <Updates />
      </div>
      {note && row("What's new in this version", "Read", () => setNews(true))}
      {row("Everything VoxPlume can do", all ? "Hide" : "Show", () =>
        setAll(!all),
      )}
      {all && <FeatureList />}
      <div className="mt-[18px]">
        <SettingsGroup title="On this PC">
          <AppDataDirectory descriptionMode="tooltip" grouped={true} />
          <LogDirectory grouped={true} />
        </SettingsGroup>
      </div>
      <div className="mt-[18px]">
        <Licences />
      </div>
      {note && (
        <WhatsNewModal
          note={note}
          open={news}
          onDismiss={() => setNews(false)}
        />
      )}
    </Page>
  );
};
