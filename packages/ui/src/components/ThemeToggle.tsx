"use client";

import React from "react";
import { useTheme } from "../providers/ThemeProvider";
import { Button } from "./Button";

export function ThemeToggle() {
  const { mounted, theme, toggleTheme } = useTheme();

  return (
    <Button
      variant="outline"
      type="button"
      onClick={toggleTheme}
      className="min-w-28"
      aria-label="Toggle theme"
    >
      {mounted ? (theme === "dark" ? "Switch Light" : "Switch Dark") : "Theme"}
    </Button>
  );
}
