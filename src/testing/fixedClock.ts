import { beforeEach, vi } from "vitest";

// Texts such as "19s ago" change at the edge of a second, so a test that reads
// the real clock fails now and then. Timers stay real; a test that needs those
// too calls `vi.useFakeTimers()` itself.
const NOW = new Date("2026-12-24T09:00:00Z");

function holdTheClock(): void {
  vi.useFakeTimers({ toFake: ["Date"], now: NOW });
}

// Before any module is imported, for those that read the clock at once.
holdTheClock();
beforeEach(holdTheClock);
