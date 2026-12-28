<script setup lang="ts">
import { keyListLabels } from "./data";

const rows = keyListLabels();
</script>

<template>
  <dl class="signs signs--keys">
    <div v-for="row in rows" :key="row.label">
      <dt class="signs__keys">
        <template v-for="(key, index) in row.keys" :key="index">
          <span v-if="!key.differs"><kbd>{{ key.mac }}</kbd></span>
          <template v-else>
            <span class="os os--macos"><kbd>{{ key.mac }}</kbd></span>
            <span class="os os--windows"><kbd>{{ key.other }}</kbd></span>
            <span class="os os--linux"><kbd>{{ key.other }}</kbd></span>
            <span class="os os--other">
              <kbd>{{ key.mac }}</kbd> <span class="signs__or">or</span> <kbd>{{ key.other }}</kbd>
            </span>
          </template>
        </template>
      </dt>
      <dd>{{ row.label }}</dd>
    </div>
  </dl>
</template>
