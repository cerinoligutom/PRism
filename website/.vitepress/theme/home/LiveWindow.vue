<script setup lang="ts">
import { withBase } from "vitepress";
import { onBeforeUnmount, onMounted, ref } from "vue";
import SitePicture from "../ui/SitePicture.vue";
import PrismGlow from "./PrismGlow.vue";

const src = withBase("/try/index.html?at=" + encodeURIComponent("/?pr=1:PR_kwDO_mock_482"));
const frame = ref(false);
let query: MediaQueryList | undefined;

const update = (): void => {
  frame.value = query?.matches ?? false;
};

onMounted(() => {
  query = window.matchMedia("(width > 992px)");
  update();
  query.addEventListener("change", update);
});

onBeforeUnmount(() => {
  query?.removeEventListener("change", update);
});
</script>

<template>
  <section id="live" class="wrap live">
    <PrismGlow class="live__glow" />
    <div class="window rise" :class="{ 'window--live': frame }">
      <iframe
        v-if="frame"
        class="window__frame"
        :src="src"
        title="PRism with made-up pull requests"
        loading="lazy"
      />
      <div class="window__still">
        <SitePicture
          name="window"
          alt="PRism's window with the inbox and an opened pull request"
        />
      </div>
    </div>
    <p class="live__note rise">
      <span class="live__computer needs-js"><b class="live__strong">This is PRism, not a picture.</b> Click a pull request, or press <code>j</code> and <code>k</code>.</span>
      <span class="live__phone">Open this page on a computer to try PRism here.</span>
      <span>The pull requests are made up<span class="live__computer needs-js">, and nothing leaves this page</span>.</span>
    </p>
  </section>
</template>

<style scoped>
.live {
  position: relative;
  margin-top: clamp(3.5rem, 6vw, 5.5rem);
}

.live__glow {
  top: -15rem;
  height: 34rem;
}

.window {
  border: 1px solid var(--border-2);
  border-radius: 12px;
  overflow: hidden;
  background: var(--bg-1);
  box-shadow: 0 24px 70px rgb(0 0 0 / 0.6);
}

:root[data-theme="light"] .window {
  box-shadow: 0 24px 60px rgb(20 16 40 / 0.13);
}

/* The app in the frame has a text size of its own, so the space it gets is in px
 * and doesn't depend on the size of the text around it. */
.window__frame {
  width: 100%;
  height: 784px;
  border: 0;
}

.window__still {
  display: block;
}

.window--live .window__still {
  display: none;
}

/* Holds the frame's height until the frame is mounted, so the page doesn't jump. */
@media (width > 992px) {
  html[data-js] .window:not(.window--live) .window__still {
    height: 784px;
    overflow: hidden;
  }
}

.live__note {
  display: flex;
  justify-content: space-between;
  gap: 0.25rem 2rem;
  flex-wrap: wrap;
  margin-top: 1rem;
  font-size: 0.9375rem;
  color: var(--text-faint);
}

.live__strong {
  color: var(--text-strong);
  font-weight: 600;
}

@media (width > 992px) {
  .live__phone {
    display: none;
  }
}

@media (max-width: 992px) {
  .window__frame,
  .live__computer {
    display: none;
  }
}

@media (max-width: 40rem) and (max-width: 992px) {
  .window {
    border-radius: 9px;
    margin-right: calc(-1 * var(--edge));
    border-right: 0;
    border-top-right-radius: 0;
    border-bottom-right-radius: 0;
  }

  .window__still :deep(img) {
    width: 46rem;
    max-width: none;
  }
}
</style>
