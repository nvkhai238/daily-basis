export interface HubTask {
  id: string;
  date: string;
  startTime: string;
  endTime: string | null;
  title: string;
  category: string;
  priority: string;
  status: string;
  recurrence: string;
  sortOrder: number;
}
export interface HubHabit {
  id: string;
  name: string;
  icon: string;
  targetDaysPerWeek: number;
  completed: boolean;
  currentStreak: number;
}
export interface HubWallet {
  id: string;
  name: string;
  type: string;
  balance: number;
  icon: string | null;
  isDefault: boolean;
}
export interface HubExpense {
  id: string;
  walletId: string | null;
  time: string;
  description: string;
  amount: number;
  category: string;
}
export interface HubWellness {
  mood: string;
  energyLevel: number | null;
  waterGlasses: number;
  sleepHours: number | null;
  reflection: string | null;
}
export interface HubNote {
  id?: string;
  date: string;
  title: string;
  content: string;
  tags: string[];
  subjectId?: string | null;
}
export interface HubData {
  user: {
    id: string;
    email: string;
    displayName: string;
    avatarInitial: string;
  };
  date: string;
  lunar: {
    day: number;
    month: number;
    year: number;
    isLeapMonth: boolean;
    canChiDay: string;
    canChiMonth: string;
    canChiYear: string;
    isHoangDao: boolean;
    hoangDaoHours: string[];
    solarTerm: string;
    shouldDo: string[];
    avoid: string[];
  };
  lunarEvents: { id: string; title: string }[];
  tasks: HubTask[];
  habits: HubHabit[];
  wellness: HubWellness | null;
  note: HubNote | null;
  wallets: HubWallet[];
  expenses: HubExpense[];
  dailyExpenseTotal: number;
  dailyExpenseLimit: number;
  pomodoroStats: {
    completedSessions: number;
    focusMinutes: number;
    target: number;
    sessions: {
      id: string;
      taskId: string | null;
      mode: string;
      durationMinutes: number;
      tag: string | null;
    }[];
  };
}
