import React from "react";

interface ButtonProps extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  variant?:
    | "primary"
    | "primary-soft"
    | "secondary"
    | "outline"
    | "warning"
    | "danger"
    | "danger-ghost"
    | "ghost";
  size?: "sm" | "md" | "lg";
}

export const Button: React.FC<ButtonProps> = ({
  children,
  className = "",
  variant = "primary",
  size = "md",
  ...props
}) => {
  const baseClasses =
    "inline-flex items-center justify-center gap-1.5 font-semibold rounded-control border transition-colors duration-[120ms] disabled:border-dashed disabled:bg-surface-disabled disabled:text-ink-3 disabled:cursor-not-allowed cursor-pointer";

  const variantClasses = {
    primary:
      "cut-corner text-on-primary bg-primary border-primary hover:bg-primary-hover hover:border-primary-hover",
    "primary-soft":
      "bg-surface border-line-strong text-ink-2 hover:text-text hover:border-text",
    secondary:
      "bg-surface border-line-strong text-ink-2 hover:text-text hover:border-text",
    outline:
      "bg-surface border-line-strong text-ink-2 hover:text-text hover:border-text",
    warning:
      "bg-surface border-text border-dashed text-text hover:bg-surface-2",
    // Delete and Remove are ink with a dashed edge; red is only for mistakes.
    danger:
      "bg-surface border-dashed border-text text-text hover:bg-primary hover:text-on-primary",
    "danger-ghost":
      "text-ink-2 border-transparent hover:border-dashed hover:border-text hover:text-text",
    ghost:
      "text-current border-transparent hover:bg-wash hover:border-line-strong",
  };

  const sizeClasses = {
    sm: "min-h-8 px-2.5 text-xs",
    md: "min-h-10 px-3.5 text-[13px]",
    lg: "min-h-11 px-4 text-sm",
  };

  return (
    <button
      className={`${baseClasses} ${variantClasses[variant]} ${sizeClasses[size]} ${className}`}
      {...props}
    >
      {children}
    </button>
  );
};
