import { Card, CardContent, CardHeader } from "@robotz/ui";

const cards = [
  { title: "My Courses", value: "0", note: "No enrollments yet." },
  { title: "Certificates", value: "0", note: "No issued certificates yet." },
  { title: "Transactions", value: "0", note: "No payment records yet." }
];

export default function DashboardPage() {
  return (
    <div className="space-y-6">
      <div className="space-y-2">
        <h1 className="text-3xl font-bold text-foreground">Student Dashboard</h1>
        <p className="text-muted-foreground">Academy dashboard migrated from the legacy route group.</p>
      </div>

      <div className="grid gap-4 md:grid-cols-3">
        {cards.map((card) => (
          <Card key={card.title}>
            <CardHeader>
              <p className="text-sm font-medium text-muted-foreground">{card.title}</p>
            </CardHeader>
            <CardContent>
              <p className="text-3xl font-semibold text-foreground">{card.value}</p>
              <p className="mt-2 text-sm text-muted-foreground">{card.note}</p>
            </CardContent>
          </Card>
        ))}
      </div>
    </div>
  );
}
