import Link from "next/link";
import { Button, Card, CardContent, CardHeader } from "@robotz/ui";
import { getApiBaseUrl, getSiwsNonceUrl } from "../src/config/api";

const quickStats = [
  { title: "Courses", value: "2" },
  { title: "Learners", value: "0" },
  { title: "Certificates", value: "0" }
];

export default function AcademyHomePage() {
  const apiBaseUrl = getApiBaseUrl();
  const siwsNonceUrl = getSiwsNonceUrl();

  return (
    <div className="space-y-12">
      <section className="brand-hero rounded-3xl border border-border/70 p-8 md:p-12">
        <h1 className="text-4xl font-bold tracking-tight text-foreground md:text-5xl">Robotz Academy</h1>
        <p className="mt-4 max-w-3xl text-muted-foreground">
          The academy app is now isolated in its own workspace with token-driven theming and
          shared UI primitives.
        </p>
        <div className="mt-6 flex flex-wrap gap-3">
          <Link href="/courses">
            <Button>Browse Courses</Button>
          </Link>
          <Link href="/dashboard">
            <Button variant="outline">Open Dashboard</Button>
          </Link>
        </div>
      </section>

      <Card className="border-border/70">
        <CardHeader>
          <h2 className="text-lg font-semibold text-foreground">SIWS Backend Integration</h2>
        </CardHeader>
        <CardContent className="space-y-2 text-sm text-muted-foreground">
          <p>
            Static frontend export is enabled. Sign-in with Solana should call your Rust backend
            API instead of Next route handlers.
          </p>
          <p>
            API base URL: <span className="font-medium text-foreground">{apiBaseUrl}</span>
          </p>
          <p>
            Nonce endpoint placeholder: <span className="font-medium text-foreground">{siwsNonceUrl}</span>
          </p>
        </CardContent>
      </Card>

      <section className="grid gap-4 md:grid-cols-3">
        {quickStats.map((stat) => (
          <Card key={stat.title}>
            <CardHeader>
              <h2 className="text-sm font-medium text-muted-foreground">{stat.title}</h2>
            </CardHeader>
            <CardContent>
              <p className="text-3xl font-semibold text-foreground">{stat.value}</p>
            </CardContent>
          </Card>
        ))}
      </section>
    </div>
  );
}
