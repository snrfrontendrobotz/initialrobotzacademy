import { ComingSoon } from "@robotz/ui";

export default function AdminPage() {
  return (
    <ComingSoon
      product="Robotz Admin"
      summary="An authority-grade control center for policy enforcement, permissions, and operational oversight across all Robotz web properties."
      bullets={[
        "Role-based access and policy controls",
        "System health, logs, and incident workflows",
        "Secure approval paths for privileged actions"
      ]}
    />
  );
}
