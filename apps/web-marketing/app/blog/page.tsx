import Link from "next/link";
import { Card, CardContent, CardHeader } from "@robotz/ui";

const posts = [
  {
    slug: "welcome-to-robotz",
    title: "Welcome to Robotz Academy",
    excerpt: "The platform vision and the rollout path for the Robotz universe."
  },
  {
    slug: "solana-for-builders",
    title: "Solana for Builders",
    excerpt: "Why the execution layer matters for high-speed educational products."
  }
];

export default function BlogPage() {
  return (
    <div className="space-y-6">
      <div className="space-y-2">
        <h1 className="text-3xl font-bold text-foreground">Blog</h1>
        <p className="text-muted-foreground">Roadmaps, product updates, and ecosystem strategy.</p>
      </div>
      <div className="grid gap-4">
        {posts.map((post) => (
          <Link key={post.slug} href={`/blog/${post.slug}`}>
            <Card className="border-border/70 transition hover:bg-muted/40">
              <CardHeader>
                <h2 className="text-xl font-semibold text-foreground">{post.title}</h2>
              </CardHeader>
              <CardContent>
                <p className="text-sm text-muted-foreground">{post.excerpt}</p>
              </CardContent>
            </Card>
          </Link>
        ))}
      </div>
    </div>
  );
}
