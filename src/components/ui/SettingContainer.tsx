import React from "react";
import { InfoTooltip } from "./InfoTooltip";

interface SettingContainerProps {
  title: string;
  description: string;
  children: React.ReactNode;
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
  layout?: "horizontal" | "stacked";
  disabled?: boolean;
  tooltipPosition?: "top" | "bottom";
  /** Horizontal only: the control takes the row's free width, for content that fits itself to it. */
  grow?: boolean;
}

export const SettingContainer: React.FC<SettingContainerProps> = ({
  title,
  description,
  children,
  grouped = false,
  layout = "horizontal",
  disabled = false,
  grow = false,
}) => {
  const containerClasses = grouped
    ? "py-2"
    : "py-2 border-b border-line-strong";

  const faded = disabled ? "opacity-60" : "";
  const text = (
    <div className="flex items-center gap-[6px]">
      <h3 className={`text-[14px] leading-5 font-semibold ${faded}`}>
        {title}
      </h3>
      {description && <InfoTooltip text={description} />}
    </div>
  );

  if (layout === "stacked") {
    return (
      <div className={containerClasses}>
        <div className="mb-2">{text}</div>
        <div className="w-full">{children}</div>
      </div>
    );
  }

  // Horizontal layout (default)
  return (
    <div
      className={`flex flex-wrap items-center justify-between gap-x-4 gap-y-2 min-h-[52px] py-2 ${
        grouped ? "" : "border-b border-line-strong"
      }`}
    >
      <div className={grow ? "max-w-2/3 shrink-0" : "min-w-[200px] flex-1"}>
        {text}
      </div>
      <div
        className={
          grow
            ? "relative flex min-w-[220px] flex-1 justify-end"
            : "relative shrink-0"
        }
      >
        {children}
      </div>
    </div>
  );
};
