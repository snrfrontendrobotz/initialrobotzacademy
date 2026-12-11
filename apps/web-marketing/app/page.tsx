import Link from "next/link";
import { Button, Card, CardContent, CardHeader } from "@robotz/ui";
import { getAppLinks } from "../src/config/appLinks";

const highlights = [
  {
    title: "Interactive Learning",
    description: "Hands-on programs and guided projects designed for practical outcomes."
  },
  {
    title: "Web3 Rails",
    description: "Wallet-native access, on-chain signals, and verifiable progress."
  },
  {
    title: "Ecosystem Reach",
    description: "Cross-platform routes spanning academy, builder, investor, and admin."
  }
];

export default function MarketingHomePage() {
  const academyHref = getAppLinks().find((item) => item.id === "academy")?.href ?? "#";

  return (
    <div className="space-y-16">
      <section className="brand-hero rounded-3xl border border-border/70 p-8 md:p-14">
        <div className="max-w-3xl space-y-6">
          <p className="inline-flex rounded-full bg-muted px-3 py-1 text-xs font-semibold uppercase tracking-wide text-muted-foreground">
            Robotz Universe
          </p>
          <h1 className="text-4xl font-bold tracking-tight text-foreground md:text-6xl">
            Learn. Build. Conquer.
          </h1>
          <p className="text-lg text-muted-foreground">
            Robotz Marketing is the front door to a multi-app platform designed for education,
            execution, investing, and operational control.
          </p>
          <div className="flex flex-wrap items-center gap-3">
            <Link href="/blog">
              <Button>Read Updates</Button>
            </Link>
            <Link href={academyHref}>
              <Button variant="outline">Enter Academy</Button>
            </Link>
          </div>
        </div>
      </section>

      <section>
        <div className="grid gap-5 md:grid-cols-3">
          {highlights.map((item) => (
            <Card key={item.title} className="border-border/70">
              <CardHeader>
                <h2 className="text-lg font-semibold text-foreground">{item.title}</h2>
              </CardHeader>
              <CardContent>
                <p className="text-sm text-muted-foreground">{item.description}</p>
              </CardContent>
            </Card>
          ))}
        </div>
      </section>
    </div>
  );
}
