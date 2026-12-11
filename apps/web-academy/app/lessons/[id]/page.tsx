const LESSON_IDS = ["1", "2", "3"];

type Params = { params: { id: string } };

export function generateStaticParams() {
  return LESSON_IDS.map((id) => ({ id }));
}

export default function LessonPage({ params }: Params) {
  return (
    <section className="brand-hero rounded-3xl border border-border/70 p-8 md:p-12">
      <h1 className="text-3xl font-bold text-foreground">Lesson #{params.id}</h1>
      <p className="mt-4 max-w-3xl text-muted-foreground">
        Lesson playback, notes, and progress tracking will be connected to backend learning
        services from this route.
      </p>
    </section>
  );
}
