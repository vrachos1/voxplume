import React from "react";

import NoticeChip from "./NoticeChip";
import TranscriptionStatus from "./TranscriptionStatus";
import UpdateChip from "./UpdateChip";

/** Work in progress and messages, shown only while there is some. */
const SidebarStatus: React.FC<{
  onShowHistory: () => void;
  onShowUpdate: () => void;
}> = ({ onShowHistory, onShowUpdate }) => (
  <div className="mt-auto flex flex-col items-start gap-2 px-[22px] pb-4 pt-2 font-mono text-[11.5px] text-ink-2 empty:hidden">
    <TranscriptionStatus onShowHistory={onShowHistory} />
    <NoticeChip />
    <UpdateChip onOpen={onShowUpdate} />
  </div>
);

export default SidebarStatus;
