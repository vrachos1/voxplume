/* eslint-disable i18next/no-literal-string -- not yet translated */
import React from "react";
import { useUpdate } from "@/hooks/useUpdate";

/** Says a new version is waiting, and opens where it is installed. */
const UpdateChip: React.FC<{ onOpen: () => void }> = ({ onOpen }) => {
  const update = useUpdate();
  if (!update) return null;

  return (
    <button
      type="button"
      onClick={onOpen}
      className="cursor-pointer font-semibold text-text underline focus:outline-none focus-visible:ring-1 focus-visible:ring-logo-primary"
    >
      Update to {update.version}
    </button>
  );
};

export default UpdateChip;
