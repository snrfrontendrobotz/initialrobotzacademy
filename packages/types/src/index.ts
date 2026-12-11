export type AppId = "marketing" | "academy" | "builder" | "investor" | "admin";

export type AppLink = {
  id: AppId;
  label: string;
  href: string;
};
