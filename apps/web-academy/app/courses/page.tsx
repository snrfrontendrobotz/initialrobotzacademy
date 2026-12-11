import Link from "next/link";
import { Card, CardContent, CardFooter, CardHeader, Button } from "@robotz/ui";

const courses = [
  {
    slug: "mastering-solana-dapps",
    title: "Mastering Solana dApps",
    price: "25 USDC",
    summary: "Build and ship production-grade Solana applications."
  },
  {
    slug: "psychtech-mind-and-machine",
    title: "PsychTech: Mind & Machine",
    price: "30 USDC",
    summary: "Explore cognition, interface design, and machine-assisted learning."
  }
];

export default function CoursesPage() {
  return (
    <div className="space-y-6">
      <div className="space-y-2">
        <h1 className="text-3xl font-bold text-foreground">Courses</h1>
        <p className="text-muted-foreground">Catalog routes migrated into the academy workspace.</p>
      </div>

      <div className="grid gap-4 md:grid-cols-2">
        {courses.map((course) => (
          <Card key={course.slug} className="border-border/70">
            <CardHeader>
              <h2 className="text-xl font-semibold text-foreground">{course.title}</h2>
            </CardHeader>
            <CardContent>
              <p className="text-sm text-muted-foreground">{course.summary}</p>
              <p className="mt-3 text-sm font-medium text-foreground">{course.price}</p>
            </CardContent>
            <CardFooter>
              <Link href={`/courses/${course.slug}`}>
                <Button>View Course</Button>
              </Link>
            </CardFooter>
          </Card>
        ))}
      </div>
    </div>
  );
}
