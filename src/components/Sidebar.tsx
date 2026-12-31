import SidebarStatus from "./sidebar-status/SidebarStatus";
import React from "react";
import { useTranslation } from "react-i18next";
import {
  Cog,
  FlaskConical,
  History,
  Info,
  Sparkles,
  Users,
  House,
  Mic,
  BookA,
  SpellCheck,
  PenLine,
} from "lucide-react";
import { WordsPage } from "./settings/words/WordsPage";
import { WritingPage } from "./settings/writing/WritingPage";
import { CheckingPage } from "./settings/checking/CheckingPage";
import BrandLogo from "./icons/BrandLogo";
import { useSettings } from "../hooks/useSettings";
import {
  GeneralSettings,
  HistorySettings,
  AboutSettings,
  PostProcessingSettings,
} from "./settings";
import { MeetingsPage } from "./settings/meetings/MeetingsPage";

export type SidebarSection = keyof typeof SECTIONS_CONFIG;

interface IconProps {
  width?: number | string;
  height?: number | string;
  size?: number | string;
  className?: string;
  [key: string]: any;
}

interface SectionConfig {
  labelKey: string;
  icon: React.ComponentType<IconProps>;
  /** `null` when App renders the section itself (Home and Debug). */
  component: React.ComponentType | null;
  enabled: (settings: any) => boolean;
}

export const SECTIONS_CONFIG = {
  home: {
    labelKey: "sidebar.home",
    icon: House,
    component: null,
    enabled: () => true,
  },
  general: {
    labelKey: "sidebar.dictate",
    icon: Mic,
    component: GeneralSettings,
    enabled: () => true,
  },
  checking: {
    labelKey: "sidebar.correct",
    icon: SpellCheck,
    component: CheckingPage,
    enabled: () => true,
  },
  writing: {
    labelKey: "sidebar.rewrite",
    icon: PenLine,
    component: WritingPage,
    enabled: () => true,
  },
  meetings: {
    labelKey: "sidebar.meetings",
    icon: Users,
    component: MeetingsPage,
    enabled: () => true,
  },
  words: {
    labelKey: "sidebar.words",
    icon: BookA,
    component: WordsPage,
    enabled: () => true,
  },
  history: {
    labelKey: "sidebar.history",
    icon: History,
    component: HistorySettings,
    enabled: () => true,
  },
  postprocessing: {
    labelKey: "sidebar.postProcessing",
    icon: Sparkles,
    component: PostProcessingSettings,
    enabled: (settings) => settings?.post_process_enabled ?? false,
  },
  advanced: {
    labelKey: "sidebar.settings",
    icon: Cog,
    component: null,
    enabled: () => true,
  },
  debug: {
    labelKey: "sidebar.debug",
    icon: FlaskConical,
    component: null,
    enabled: (settings) => settings?.debug_mode ?? false,
  },
  about: {
    labelKey: "sidebar.about",
    icon: Info,
    component: AboutSettings,
    enabled: () => true,
  },
} as const satisfies Record<string, SectionConfig>;

interface SidebarProps {
  activeSection: SidebarSection;
  onSectionChange: (section: SidebarSection) => void;
  onShowHistory: () => void;
}

export const Sidebar: React.FC<SidebarProps> = ({
  activeSection,
  onSectionChange,
  onShowHistory,
}) => {
  const { t } = useTranslation();
  const { settings } = useSettings();

  const availableSections = Object.entries(SECTIONS_CONFIG)
    .filter(([_, config]) => config.enabled(settings))
    .map(([id, config]) => ({ id: id as SidebarSection, ...config }));

  return (
    <div className="flex flex-col w-44 min-[833px]:w-[220px] shrink-0 h-full overflow-y-auto border-e border-line-strong bg-surface-2">
      <div className="flex h-[68px] shrink-0 items-center border-b border-line-strong px-[22px]">
        <BrandLogo />
      </div>
      <nav className="flex flex-col gap-1 p-3">
        {availableSections.map((section) => {
          const Icon = section.icon;
          const isActive = activeSection === section.id;

          return (
            <button
              type="button"
              key={section.id}
              aria-current={isActive ? "page" : undefined}
              className={`flex min-h-11 w-full items-center gap-3 rounded-control border px-3 text-start text-sm cursor-pointer transition-colors duration-[120ms] ${
                isActive
                  ? "cut-corner border-primary bg-primary font-semibold text-on-primary"
                  : "border-transparent font-medium text-ink-2 hover:border-line-strong hover:bg-surface hover:text-text"
              }`}
              onClick={() => onSectionChange(section.id)}
            >
              <Icon
                width={20}
                height={20}
                strokeWidth={1.5}
                className="shrink-0"
              />
              <span className="truncate" title={t(section.labelKey)}>
                {t(section.labelKey)}
              </span>
            </button>
          );
        })}
      </nav>
      <SidebarStatus
        onShowHistory={onShowHistory}
        onShowUpdate={() => onSectionChange("about")}
      />
    </div>
  );
};
