import type { Metadata } from "next";
import type { ReactNode } from "react";
import "./globals.css";
import { AppShell, ThemeProvider } from "@robotz/ui";
import { getAppLinks } from "../src/config/appLinks";

export const metadata: Metadata = {
  title: "Robotz Marketing",
  description: "Robotz Platform - Robotz Marketing"
};

const links = getAppLinks();

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html lang="en" data-app="marketing" data-theme="dark" suppressHydrationWarning>
      <body>
        <ThemeProvider defaultTheme="dark">
          <AppShell appId="marketing" title="Robotz Marketing" links={links}>
            {children}
          </AppShell>
        </ThemeProvider>
      </body>
    </html>
  );
}
