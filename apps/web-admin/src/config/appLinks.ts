import type { AppLink } from "@robotz/types";

const FALLBACK_URLS = {
  marketing: "https://robotzacademy.test:8450",
  academy: "https://academy.robotzacademy.test:8450",
  builder: "https://builder.robotzacademy.test:8450",
  investor: "https://investor.robotzacademy.test:8450",
  admin: "https://admin.robotzacademy.test:8450"
} as const;

export function getAppLinks(): AppLink[] {
  return [
    {
      id: "marketing",
      label: "Marketing",
      href: process.env.NEXT_PUBLIC_MARKETING_URL || FALLBACK_URLS.marketing
    },
    {
      id: "academy",
      label: "Academy",
      href: process.env.NEXT_PUBLIC_ACADEMY_URL || FALLBACK_URLS.academy
    },
    {
      id: "builder",
      label: "Builder",
      href: process.env.NEXT_PUBLIC_BUILDER_URL || FALLBACK_URLS.builder
    },
    {
      id: "investor",
      label: "Investor",
      href: process.env.NEXT_PUBLIC_INVESTOR_URL || FALLBACK_URLS.investor
    },
    {
      id: "admin",
      label: "Admin",
      href: process.env.NEXT_PUBLIC_ADMIN_URL || FALLBACK_URLS.admin
    }
  ];
}
