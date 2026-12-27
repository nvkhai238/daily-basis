import { expect, test } from "vitest";
import { dueReminders } from "./reminders";
import type { Agenda } from "../types/agenda";

const empty = (date: string): Agenda => ({ date, tasks: [], events: [], bills: [], goals: [], lunarEvents: [] });
const task = (id: string, startTime: string) => ({ id, title: id, startTime });

test("only announces timed items inside the lead window", () => {
  const today = { ...empty("2026-12-25"), tasks: [task("past", "08:59"), task("now", "09:00"), task("soon", "09:10"), task("later", "09:11")] };
  expect(dueReminders(today, empty("2026-12-26"), "09:00", 10).map((item) => item.title)).toEqual(["now", "soon"]);
});

test("reaches across midnight", () => {
  const tomorrow = { ...empty("2026-12-26"), tasks: [task("early", "00:05")] };
  expect(dueReminders(empty("2026-12-25"), tomorrow, "23:58", 10)[0]?.body).toBe("Bắt đầu lúc 00:05, còn 7 phút");
});

test("a lunar event is announced the day before and again on the day", () => {
  const event = { lunarEvents: [{ id: "gio", title: "Giỗ" }] };
  const eve = dueReminders(empty("2026-12-25"), { ...empty("2026-12-26"), ...event }, "09:00", 10);
  const same = dueReminders({ ...empty("2026-12-26"), ...event }, empty("2026-12-27"), "09:00", 10);
  expect([eve[0].body, same[0].body]).toEqual(["Ngày mai, theo lịch âm", "Hôm nay, theo lịch âm"]);
  expect(eve[0].key).not.toBe(same[0].key);
});
