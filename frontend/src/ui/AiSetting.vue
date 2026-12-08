<script setup lang="ts">
import { AI_SWITCH_TEXT } from "./aiText";
import ChoiceButtons from "./ChoiceButtons.vue";
import { useSettingsStore } from "./settingsStore";

const { settings, setAi } = useSettingsStore();
</script>

<template>
  <section aria-labelledby="settings-ai-switch">
    <h3 id="settings-ai-switch" class="mb-2 font-semibold">{{ AI_SWITCH_TEXT.title }}</h3>
    <ChoiceButtons :options="AI_SWITCH_TEXT.options" :pressed="settings.ai" @pick="setAi" />
    <p class="mt-1 text-fg-muted">{{ AI_SWITCH_TEXT.hint }}</p>
  </section>
</template>
