<script setup lang="ts">
import {
  Download, ExternalLink, FileText,
} from '@lucide/vue';
import {
  defineAsyncComponent,
} from 'vue';
import {
  useSidePanel,
} from '@/client/theme-default/composables/useSidePanel';

const {
  src = '',
  label = '',
} = defineProps<{
  /** PDF source URL */
  src?: string;
  /** Display label for the PDF card */
  label?: string;
}>();

const TdPdfViewer = defineAsyncComponent(
  () => import('./TdPdfViewer.vue'),
);

const panel = useSidePanel();

function openInPanel () {
  panel.open(TdPdfViewer, {
    title: label || src.split('/').pop() || 'PDF',
    titleIcon: FileText,
    actions: [
      {
        label: 'Download',
        icon: Download,
        onClick: () => {
          const anchor = document.createElement('a');

          anchor.href = src;
          anchor.download = '';
          anchor.click();
        },
      },
      {
        label: 'Open in new tab',
        icon: ExternalLink,
        onClick: () => {
          window.open(src, '_blank', 'noopener,noreferrer');
        },
      },
    ],
    props: {
      src,
    },
  });
}
</script>

<template>
  <div
    class="td-pdf-card"
    role="button"
    tabindex="0"
    @click="openInPanel"
    @keydown.enter="openInPanel"
  >
    <span class="td-pdf-card-icon">
      <FileText :size="20" />
    </span>
    <span class="td-pdf-card-label">{{ label }}</span>
    <a
      :href="src"
      download
      class="td-pdf-card-btn"
      aria-label="Download"
      @click.stop
    >
      <Download :size="16" />
    </a>
    <a
      :href="src"
      target="_blank"
      rel="noopener noreferrer"
      class="td-pdf-card-btn"
      aria-label="Open in new tab"
      @click.stop
    >
      <ExternalLink :size="16" />
    </a>
  </div>
</template>
