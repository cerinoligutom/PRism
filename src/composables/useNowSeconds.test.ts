import { mount } from "@vue/test-utils";
import { afterEach, describe, expect, it, vi } from "vitest";
import { defineComponent, h, nextTick } from "vue";

import { useNowEverySecond } from "./useNowSeconds";

const Clock = defineComponent({
  setup() {
    const now = useNowEverySecond();
    return () => h("span", String(now.value));
  },
});

describe("useNowEverySecond", () => {
  afterEach(() => {
    vi.restoreAllMocks();
    vi.useRealTimers();
  });

  it("shares one second tick while used and stops when the last user goes", async () => {
    vi.useFakeTimers();
    vi.setSystemTime(new Date(2_000_000 * 1000));
    const setSpy = vi.spyOn(window, "setInterval");
    const clearSpy = vi.spyOn(window, "clearInterval");
    const first = mount(Clock);
    const second = mount(Clock);
    expect(first.text()).toBe("2000000");
    expect(second.text()).toBe("2000000");
    expect(setSpy).toHaveBeenCalledTimes(1);
    expect(setSpy.mock.calls[0]?.[1]).toBe(1000);

    vi.advanceTimersByTime(1000);
    await nextTick();
    expect(first.text()).toBe("2000001");
    expect(second.text()).toBe("2000001");

    first.unmount();
    expect(clearSpy).not.toHaveBeenCalled();
    vi.advanceTimersByTime(1000);
    await nextTick();
    expect(second.text()).toBe("2000002");

    second.unmount();
    expect(clearSpy).toHaveBeenCalledOnce();
  });
});
