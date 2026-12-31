// A named switch with one line saying what it does.

import { Switch } from "./Switch";

export const ToggleRow = ({
  name,
  about,
  on,
  onChange,
}: {
  name: string;
  about: string;
  on: boolean;
  onChange: (on: boolean) => void;
}) => (
  <div className="flex min-h-[56px] items-center justify-between gap-3 py-2">
    <span className="text-[14px] font-semibold">
      {name}
      <span className="block text-[12.5px] font-normal text-ink-2">
        {about}
      </span>
    </span>
    <Switch checked={on} ariaLabel={name} onChange={onChange} />
  </div>
);
