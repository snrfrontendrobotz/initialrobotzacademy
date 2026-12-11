import Link from "next/link";
import { Card, CardContent, CardHeader } from "@robotz/ui";

const companies = [
  {
    slug: "beyond-you-net",
    name: "Beyond You Net",
    blurb: "Growth systems, media strategy, and brand acceleration."
  },
  {
    slug: "robotz-labs",
    name: "Robotz Labs",
    blurb: "Research and product incubation across AI and Web3." 
  }
];

export default function CompaniesPage() {
  return (
    <div className="space-y-6">
      <div className="space-y-2">
        <h1 className="text-3xl font-bold text-foreground">Subsidiaries</h1>
        <p className="text-muted-foreground">Connected ventures inside the Robotz platform network.</p>
      </div>

      <div className="grid gap-4 md:grid-cols-2">
        {companies.map((company) => (
          <Link key={company.slug} href={`/companies/${company.slug}`}>
            <Card className="border-border/70 transition hover:bg-muted/40">
              <CardHeader>
                <h2 className="text-xl font-semibold text-foreground">{company.name}</h2>
              </CardHeader>
              <CardContent>
                <p className="text-sm text-muted-foreground">{company.blurb}</p>
              </CardContent>
            </Card>
          </Link>
        ))}
      </div>
    </div>
  );
}
