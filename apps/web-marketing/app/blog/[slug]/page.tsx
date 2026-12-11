const BLOG_SLUGS = ["welcome-to-robotz", "solana-for-builders"];

type Params = { params: { slug: string } };

export function generateStaticParams() {
  return BLOG_SLUGS.map((slug) => ({ slug }));
}

export default function BlogPostPage({ params }: Params) {
  return (
    <article className="brand-hero rounded-3xl border border-border/70 p-8 md:p-12">
      <h1 className="text-3xl font-bold text-foreground md:text-4xl">
        {params.slug.replace(/-/g, " ")}
      </h1>
      <p className="mt-4 max-w-3xl text-muted-foreground">
        This post route is ready for MDX or CMS integration. The token system already controls
        all colors for light and dark variants without component-level color rewrites.
      </p>
    </article>
  );
}
