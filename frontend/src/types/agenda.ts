export interface Agenda {
  date: string;
  tasks: { id: string; title: string; startTime: string }[];
  events: { id: string; title: string; location: string | null; startTime: string | null; endTime: string | null; feedName: string }[];
  bills: { id: string; description: string; amount: number; type: "expense" | "income"; dueDate: string }[];
  goals: { id: string; name: string }[];
  lunarEvents: { id: string; title: string }[];
}
