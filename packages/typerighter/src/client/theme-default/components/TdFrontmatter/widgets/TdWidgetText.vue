<script setup lang="ts">
import {
  computed,
} from 'vue';
import {
  LucideFileText,
} from '@lucide/vue';
import {
  extractRef,
  isImageRef,
} from './ref';
import {
  useSiteConfig,
} from '@/client/app';
import {
  formatDateString,
  type PropertyDescriptor,
} from '@/shared';

const {
  definition,
  value,
} = defineProps<{
  /** Property descriptor */
  definition: PropertyDescriptor;
  /** Raw value */
  value: unknown;
}>();

const {
  withBase,
} = useSiteConfig();

const stringValue = computed(() => typeof value === 'string' ? value.trim() : '');
const refObject = computed(() => extractRef(value));
const isImage = computed(() => refObject.value
  ? refObject.value.isImage
  : (0 < stringValue.value.length && isImageRef({
    url: stringValue.value,
  })));

const rawUrl = computed(() => refObject.value ? refObject.value.url : stringValue.value);
const targetUrl = computed(() => withBase(rawUrl.value));

const isFileDownload = computed(() => {
  if (!stringValue.value || !stringValue.value.includes('.') || stringValue.value.includes(' ')) return false;

  return stringValue.value.endsWith('.pdf')
    || stringValue.value.endsWith('.zip')
    || stringValue.value.endsWith('.doc')
    || stringValue.value.endsWith('.docx');
});

function format (value_: unknown): string {
  if (value_ === undefined || value_ === null) return '';

  if (typeof value_ === 'object' && !Array.isArray(value_)) {
    const object = value_ as Record<string, unknown>;

    switch (object['_type']) {
    case 'date':
    case 'datetime':
    case 'time':
      return typeof object['value'] === 'string' ? formatDateString(object['value']) : '';
    }
  }

  if (definition.widget === 'date') return formatDateString(String(value_));

  return String(value_);
}
</script>

<template>
  <!-- Image preview: fixed size, clickable opening in a new tab -->
  <a
    v-if="isImage"
    :href="targetUrl"
    target="_blank"
    rel="noopener noreferrer"
    class="td-widget-image-preview"
    :title="refObject ? refObject.name : stringValue"
  >
    <img
      :src="targetUrl"
      :alt="refObject ? refObject.name : stringValue"
      class="td-widget-image-img"
      loading="lazy"
    >
  </a>

  <!-- Non-image file link if string contains file extension -->
  <a
    v-else-if="isFileDownload"
    :href="targetUrl"
    target="_blank"
    rel="noopener noreferrer"
    class="td-widget-file-link"
  >
    <LucideFileText class="td-widget-file-icon" />
    <span class="td-widget-file-name">{{ stringValue.split('/').pop() ?? stringValue }}</span>
  </a>

  <!-- Normal formatted text -->
  <template v-else>
    {{ format(value) }}
  </template>
</template>

<style scoped>
.td-widget-image-preview {
  display: inline-block;
  width: 180px;
  height: 260px;
  border-radius: 8px;
  overflow: hidden;
  border: 1px solid var(--color-td-line-soft);
  box-shadow: 0 2px 6px color-mix(in srgb, var(--color-td-ink) 8%, transparent);
  transition: transform var(--duration-td-fast) var(--ease-td-out-quart), box-shadow var(--duration-td-fast) var(--ease-td-out-quart);
  vertical-align: middle;
  background-color: var(--color-td-surface);
}

.td-widget-image-preview:hover {
  transform: scale(1.02);
  box-shadow: 0 4px 12px color-mix(in srgb, var(--color-td-ink) 12%, transparent);
}

.td-widget-image-img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
  margin: 0 !important;
}

.td-widget-file-link {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  color: var(--color-td-ink-3);
  text-decoration: none;
  font-size: var(--font-size-td-base);
  line-height: 1.4;
  padding: 4px 8px;
  border-radius: 4px;
  background-color: var(--color-td-surface);
  border: 1px solid var(--color-td-line-soft);
  transition: background-color var(--duration-td-fast) var(--ease-td-out-quart), border-color var(--duration-td-fast) var(--ease-td-out-quart);
}

.td-widget-file-link:hover {
  background-color: var(--color-td-hover);
  text-decoration: none;
}

.td-widget-file-icon {
  width: 20px;
  height: 20px;
  flex-shrink: 0;
  color: var(--color-td-ink-4);
}

.td-widget-file-name {
  word-break: break-all;
}
</style>
