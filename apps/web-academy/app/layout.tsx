import type { Metadata } from "next";
import type { ReactNode } from "react";
import "./globals.css";
import { AppShell, ThemeProvider } from "@robotz/ui";
import { getAppLinks } from "../src/config/appLinks";

export const metadata: Metadata = {
  title: "Robotz Academy",
  description: "Robotz Platform - Robotz Academy"
};

const links = getAppLinks();

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html lang="en" data-app="academy" data-theme="dark" suppressHydrationWarning>
      <body>
        <ThemeProvider defaultTheme="dark">
          <AppShell appId="academy" title="Robotz Academy" links={links}>
            {children}
          </AppShell>
        </ThemeProvider>
      </body>
    </html>
  );
}
