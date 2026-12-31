// The Models page's table, for lists that are not speech models: a search box,
// column names, sections and rows.

import React from "react";
import { Search } from "lucide-react";

export const ListPanel: React.FC<{
  query: string;
  onQuery: (query: string) => void;
  placeholder: string;
  /** Extra controls beside the search box. */
  actions?: React.ReactNode;
  children: React.ReactNode;
}> = ({ query, onQuery, placeholder, actions, children }) => (
  <div className="text-start">
    <div className="flex min-h-[44px] items-center gap-[10px] border border-field-line bg-surface px-3">
      <Search size={15} aria-hidden="true" className="shrink-0 text-ink-3" />
      <input
        type="search"
        value={query}
        onChange={(event) => onQuery(event.target.value)}
        placeholder={placeholder}
        aria-label={placeholder}
        className="h-[42px] min-w-0 flex-1 bg-transparent text-sm text-text outline-none placeholder:text-ink-3 [&::-webkit-search-cancel-button]:appearance-none"
      />
      {actions}
    </div>
    {children}
  </div>
);

export const ListSection: React.FC<{
  label: string;
  /** Column names at the right of the section's title. */
  columns?: React.ReactNode;
  children: React.ReactNode;
}> = ({ label, columns, children }) => (
  <section>
    <div className="flex items-center gap-[12px] border-b border-line-strong pt-4 pb-0.5 font-mono text-[11px] uppercase text-ink-2">
      <span className="flex-1">{label}</span>
      {columns}
    </div>
    <ul>{children}</ul>
  </section>
);

export const ListRow: React.FC<React.LiHTMLAttributes<HTMLLIElement>> = ({
  className = "",
  ...props
}) => (
  <li
    className={`flex items-center gap-[12px] border-b border-line-strong py-2 text-sm hover:bg-surface ${className}`}
    {...props}
  />
);
