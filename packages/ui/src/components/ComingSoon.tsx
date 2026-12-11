import React from "react";
import { Card, CardContent, CardHeader } from "./Card";

export function ComingSoon({
  product,
  summary,
  bullets
}: {
  product: string;
  summary: string;
  bullets: string[];
}) {
  return (
    <section className="brand-hero rounded-3xl border border-border/70 p-8 md:p-12">
      <div className="grid gap-8 lg:grid-cols-[1.4fr_1fr]">
        <div className="space-y-5">
          <p className="inline-flex rounded-full bg-muted px-3 py-1 text-xs font-semibold uppercase tracking-wide text-muted-foreground">
            Robotz Platform
          </p>
          <h1 className="text-4xl font-bold tracking-tight text-foreground md:text-5xl">{product}</h1>
          <p className="max-w-2xl text-base text-muted-foreground md:text-lg">{summary}</p>
          <ul className="grid gap-2 text-sm text-foreground/90">
            {bullets.map((item) => (
              <li key={item} className="flex items-center gap-2">
                <span className="inline-block h-2 w-2 rounded-full bg-brand1" aria-hidden="true" />
                {item}
              </li>
            ))}
          </ul>
        </div>

        <Card className="brand-glow border-border/70">
          <CardHeader>
            <h2 className="text-lg font-semibold">Launch Status</h2>
          </CardHeader>
          <CardContent className="space-y-2">
            <p className="text-sm text-muted-foreground">Planned rollout is in progress.</p>
            <p className="rounded-lg bg-primary px-3 py-2 text-sm font-medium text-primary-foreground">
              Coming Soon
            </p>
          </CardContent>
        </Card>
      </div>
    </section>
  );
}
