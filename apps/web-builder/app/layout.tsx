import type { Metadata } from "next";
import type { ReactNode } from "react";
import "./globals.css";
import { AppShell, ThemeProvider } from "@robotz/ui";
import { getAppLinks } from "../src/config/appLinks";

export const metadata: Metadata = {
  title: "Robotz Builder",
  description: "Robotz Platform - Robotz Builder"
};

const links = getAppLinks();

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html lang="en" data-app="builder" data-theme="dark" suppressHydrationWarning>
      <body>
        <ThemeProvider defaultTheme="dark">
          <AppShell appId="builder" title="Robotz Builder" links={links}>
            {children}
          </AppShell>
        </ThemeProvider>
      </body>
    </html>
  );
}
