const COMPANY_SLUGS = ["beyond-you-net", "robotz-labs"];

type Params = { params: { slug: string } };

export function generateStaticParams() {
  return COMPANY_SLUGS.map((slug) => ({ slug }));
}

export default function CompanyDetailPage({ params }: Params) {
  return (
    <section className="brand-hero rounded-3xl border border-border/70 p-8 md:p-12">
      <h1 className="text-3xl font-bold text-foreground md:text-4xl">
        {params.slug.replace(/-/g, " ")}
      </h1>
      <p className="mt-4 max-w-3xl text-muted-foreground">
        Company detail experiences are scaffolded and ready for structured data integration.
      </p>
    </section>
  );
}
