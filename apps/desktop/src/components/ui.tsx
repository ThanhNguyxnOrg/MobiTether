import type { ButtonHTMLAttributes, ReactNode } from "react";
import type { LucideIcon } from "lucide-react";

export function cn(...classes: Array<string | false | null | undefined>): string {
  return classes.filter(Boolean).join(" ");
}

export type Tone = "neutral" | "accent" | "success" | "warn" | "danger" | "info" | "violet" | "rec";

const TONE_BADGE: Record<Tone, string> = {
  neutral: "bg-surface-3 text-fg-2 ring-line-strong",
  accent: "bg-accent/12 text-accent ring-accent/30",
  success: "bg-success/12 text-success ring-success/30",
  warn: "bg-warn/12 text-warn ring-warn/30",
  danger: "bg-danger/12 text-danger ring-danger/30",
  info: "bg-info/12 text-info ring-info/30",
  violet: "bg-violet/12 text-violet ring-violet/30",
  rec: "bg-rec/15 text-rec ring-rec/40",
};

const TONE_DOT: Record<Tone, string> = {
  neutral: "bg-faint",
  accent: "bg-accent",
  success: "bg-success",
  warn: "bg-warn",
  danger: "bg-danger",
  info: "bg-info",
  violet: "bg-violet",
  rec: "bg-rec",
};

export function Dot({ tone = "neutral", pulse = false }: { tone?: Tone; pulse?: boolean }) {
  return (
    <span
      className={cn("inline-block h-1.5 w-1.5 shrink-0 rounded-full", TONE_DOT[tone], pulse && "animate-rec-pulse")}
    />
  );
}

export function Badge({
  tone = "neutral",
  dot = false,
  pulse = false,
  icon: Icon,
  className,
  children,
}: {
  tone?: Tone;
  dot?: boolean;
  pulse?: boolean;
  icon?: LucideIcon;
  className?: string;
  children: ReactNode;
}) {
  return (
    <span
      className={cn(
        "inline-flex h-5 items-center gap-1.5 whitespace-nowrap rounded-[5px] px-1.5 text-[11px] font-medium ring-1 ring-inset",
        TONE_BADGE[tone],
        className,
      )}
    >
      {dot && <Dot tone={tone} pulse={pulse} />}
      {Icon && <Icon className="h-3 w-3" strokeWidth={2.25} />}
      {children}
    </span>
  );
}

type ButtonVariant = "primary" | "secondary" | "ghost" | "danger" | "rec";

const BUTTON_VARIANT: Record<ButtonVariant, string> = {
  primary:
    "bg-accent-strong text-white shadow-[inset_0_1px_0_rgb(255_255_255/0.15)] hover:bg-accent disabled:bg-accent-strong/40",
  secondary: "bg-surface-3 text-fg ring-1 ring-inset ring-line-strong hover:bg-line hover:ring-faint/60",
  ghost: "text-fg-2 hover:bg-surface-3 hover:text-fg",
  danger: "bg-danger/12 text-danger ring-1 ring-inset ring-danger/30 hover:bg-danger/20",
  rec: "bg-rec text-white hover:bg-rec/90",
};

export function Button({
  variant = "secondary",
  size = "md",
  icon: Icon,
  kbd,
  className,
  children,
  ...rest
}: ButtonHTMLAttributes<HTMLButtonElement> & {
  variant?: ButtonVariant;
  size?: "sm" | "md" | "icon";
  icon?: LucideIcon;
  kbd?: string;
}) {
  return (
    <button
      type="button"
      className={cn(
        "inline-flex select-none items-center justify-center gap-1.5 whitespace-nowrap rounded-md font-medium transition-colors disabled:cursor-not-allowed disabled:opacity-50",
        size === "sm" && "h-8 px-2.5 text-[12px]",
        size === "md" && "h-9 px-3.5 text-[13px]",
        size === "icon" && "h-8 w-8",
        BUTTON_VARIANT[variant],
        className,
      )}
      {...rest}
    >
      {Icon && <Icon className={size === "icon" ? "h-4 w-4" : "h-3.5 w-3.5"} strokeWidth={2} />}
      {children}
      {kbd && <Kbd className="ml-1">{kbd}</Kbd>}
    </button>
  );
}

export function Kbd({ children, className }: { children: ReactNode; className?: string }) {
  return (
    <kbd
      className={cn(
        "mono inline-flex h-[18px] min-w-[18px] items-center justify-center rounded border border-line-strong bg-surface-2 px-1 text-[10px] font-medium text-muted",
        className,
      )}
    >
      {children}
    </kbd>
  );
}

export function Panel({
  title,
  icon: Icon,
  subtitle,
  actions,
  className,
  bodyClassName,
  children,
}: {
  title?: ReactNode;
  icon?: LucideIcon;
  subtitle?: ReactNode;
  actions?: ReactNode;
  className?: string;
  bodyClassName?: string;
  children: ReactNode;
}) {
  return (
    <section className={cn("flex min-h-0 min-w-0 flex-col rounded-xl border border-line bg-surface", className)}>
      {(title || actions) && (
        <header className="panel-header flex min-h-12 items-center justify-between gap-3 border-b border-line px-4 py-3">
          <div className="flex min-w-0 items-center gap-2">
            {Icon && <Icon className="h-3.5 w-3.5 shrink-0 text-muted" strokeWidth={2} />}
            <div className="min-w-0">
              <h3 className="truncate text-[12.5px] font-semibold text-fg">{title}</h3>
              {subtitle && <p className="truncate text-[11px] text-muted">{subtitle}</p>}
            </div>
          </div>
          {actions && <div className="panel-actions flex min-w-0 max-w-full flex-wrap items-center gap-1.5">{actions}</div>}
        </header>
      )}
      <div className={cn("min-h-0 flex-1", bodyClassName ?? "p-3.5")}>{children}</div>
    </section>
  );
}

export function Field({ label, hint, children }: { label: string; hint?: ReactNode; children: ReactNode }) {
  return (
    <label className="block min-w-0 space-y-1.5">
      <span className="label block">{label}</span>
      {children}
      {hint && <span className="block text-[11px] leading-relaxed text-muted">{hint}</span>}
    </label>
  );
}

export function Switch({
  checked,
  onChange,
  label,
  description,
}: {
  checked: boolean;
  onChange: (v: boolean) => void;
  label: string;
  description?: string;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      onClick={() => onChange(!checked)}
      className="flex w-full items-start gap-3 rounded-md px-1 py-1 text-left hover:bg-surface-2"
    >
      <span
        className={cn(
          "relative mt-0.5 inline-flex h-4 w-7 shrink-0 rounded-full transition-colors",
          checked ? "bg-accent-strong" : "bg-line-strong",
        )}
      >
        <span
          className={cn(
            "absolute top-0.5 h-3 w-3 rounded-full bg-white shadow transition-transform",
            checked ? "translate-x-3.5" : "translate-x-0.5",
          )}
        />
      </span>
      <span className="min-w-0">
        <span className="block text-[12.5px] font-medium text-fg">{label}</span>
        {description && <span className="block text-[11px] leading-relaxed text-muted">{description}</span>}
      </span>
    </button>
  );
}

export function Segmented<T extends string>({
  value,
  onChange,
  options,
  size = "md",
}: {
  value: T;
  onChange: (v: T) => void;
  options: Array<{ value: T; label: ReactNode }>;
  size?: "sm" | "md";
}) {
  return (
    <div className="inline-flex rounded-md bg-bg p-0.5 ring-1 ring-inset ring-line">
      {options.map((o) => (
        <button
          key={o.value}
          type="button"
          onClick={() => onChange(o.value)}
          aria-pressed={value === o.value}
          className={cn(
            "inline-flex items-center gap-1.5 rounded-[5px] font-medium transition-colors",
            size === "sm" ? "h-6 px-2 text-[11.5px]" : "h-7 px-2.5 text-[12px]",
            value === o.value
              ? "bg-surface text-fg shadow-sm ring-1 ring-inset ring-line-strong"
              : "text-muted hover:text-fg",
          )}
        >
          {o.label}
        </button>
      ))}
    </div>
  );
}

export function EmptyState({
  icon: Icon,
  title,
  body,
  action,
}: {
  icon: LucideIcon;
  title: string;
  body?: ReactNode;
  action?: ReactNode;
}) {
  return (
    <div className="flex h-full min-h-40 flex-col items-center justify-center gap-2 px-6 py-8 text-center">
      <div className="flex h-9 w-9 items-center justify-center rounded-lg bg-surface-3 ring-1 ring-line-strong">
        <Icon className="h-4 w-4 text-muted" />
      </div>
      <p className="text-[12.5px] font-medium text-fg">{title}</p>
      {body && <p className="max-w-sm text-[11.5px] leading-relaxed text-muted">{body}</p>}
      {action && <div className="pt-1">{action}</div>}
    </div>
  );
}

export function PageHeader({
  title,
  description,
  actions,
}: {
  title: string;
  description?: ReactNode;
  actions?: ReactNode;
}) {
  return (
    <div className="flex flex-wrap items-end justify-between gap-4 pb-6">
      <div className="min-w-0">
        <h1 className="text-[26px] font-semibold tracking-[-.035em] text-fg">{title}</h1>
        {description && <p className="mt-2 max-w-3xl text-[13px] leading-relaxed text-muted">{description}</p>}
      </div>
      {actions && <div className="page-actions flex items-center gap-2">{actions}</div>}
    </div>
  );
}
