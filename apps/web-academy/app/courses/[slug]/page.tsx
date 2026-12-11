import Link from "next/link";
import { Button, Card, CardContent } from "@robotz/ui";

const COURSE_SLUGS = ["mastering-solana-dapps", "psychtech-mind-and-machine"];

type Params = { params: { slug: string } };

export function generateStaticParams() {
  return COURSE_SLUGS.map((slug) => ({ slug }));
}

export default function CourseDetailPage({ params }: Params) {
  return (
    <div className="space-y-6">
      <section className="brand-hero rounded-3xl border border-border/70 p-8 md:p-12">
        <h1 className="text-3xl font-bold text-foreground md:text-4xl">
          {params.slug.replace(/-/g, " ")}
        </h1>
        <p className="mt-4 max-w-3xl text-muted-foreground">
          Course detail routing is now academy-scoped. Enrollment and payment workflows can be
          wired to backend services next.
        </p>
      </section>

      <Card>
        <CardContent className="flex flex-wrap gap-3">
          <Link href="/dashboard">
            <Button>Enroll (Mock)</Button>
          </Link>
          <Link href="/courses">
            <Button variant="outline">Back to Catalog</Button>
          </Link>
        </CardContent>
      </Card>
    </div>
  );
}
