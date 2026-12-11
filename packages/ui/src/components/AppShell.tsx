import React from "react";
import Link from "next/link";
import { ThemeToggle } from "./ThemeToggle";
import type { AppId, AppLink } from "@robotz/types";

export function AppShell({
  appId,
  title,
  links,
  children
}: {
  appId: AppId;
  title: string;
  links: AppLink[];
  children: React.ReactNode;
}) {
  return (
    <div className="min-h-screen bg-background text-foreground">
      <header className="sticky top-0 z-40 border-b border-border/80 bg-background/80 backdrop-blur">
        <div className="mx-auto flex w-full max-w-7xl items-center justify-between gap-4 px-6 py-4">
          <div className="flex items-center gap-3">
            <span className="inline-flex h-3 w-3 rounded-full bg-brand1 shadow-neon" aria-hidden="true" />
            <span className="text-base font-semibold tracking-wide">{title}</span>
          </div>

          <nav className="hidden items-center gap-2 md:flex">
            {links.map((app) => (
              <Link
                key={app.id}
                href={app.href}
                className={`rounded-lg px-3 py-2 text-sm transition ${
                  appId === app.id
                    ? "bg-primary text-primary-foreground"
                    : "bg-muted text-muted-foreground hover:text-foreground"
                }`}
              >
                {app.label}
              </Link>
            ))}
          </nav>

          <ThemeToggle />
        </div>
      </header>

      <main className="mx-auto w-full max-w-7xl px-6 py-12">{children}</main>

      <footer className="border-t border-border/80 bg-background/70">
        <div className="mx-auto w-full max-w-7xl px-6 py-6 text-sm text-muted-foreground">
          Robotz Platform Foundation. Semantic tokens + shared component system.
        </div>
      </footer>
    </div>
  );
}
