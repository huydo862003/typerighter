<script setup lang="ts">
import {
  Maximize, Minimize, X,
} from '@lucide/vue';
import {
  computed,
} from 'vue';
import {
  useClientPreferences,
} from '../composables/client-preferences/utils/useClientPreferences';
import {
  useGlobalHotkey,
} from '../composables/useHotkey';
import {
  TdKeyName,
} from '../utils/keys';
import {
  useSidePanel,
} from '../composables/useSidePanel';
import TdTooltip from './TdTooltip.vue';

const {
  isOpen, mode, canSidePanel, component: panelComponent, props: panelProps, title, titleIcon, actions, close, toggleMode,
} = useSidePanel();

const titleParts = computed(() => {
  const value = title.value;
  const dotIndex = value.lastIndexOf('.');

  if (0 < dotIndex && dotIndex < value.length - 1) {
    return {
      stem: value.slice(0, dotIndex),
      ext: value.slice(dotIndex),
    };
  }

  return {
    stem: value,
    ext: '',
  };
});

const panelWidth = useClientPreferences('td-side-panel-width', 0);

function startResize (event: PointerEvent) {
  event.preventDefault();
  document.body.style.userSelect = 'none';

  function onPointerMove (moveEvent: PointerEvent) {
    const minWidth = 320;
    const maxWidth = window.innerWidth * 0.85;

    panelWidth.value = Math.min(Math.max(window.innerWidth - moveEvent.clientX, minWidth), maxWidth);
  }

  function onPointerUp () {
    document.body.style.userSelect = '';
    window.removeEventListener('pointermove', onPointerMove);
    window.removeEventListener('pointerup', onPointerUp);
  }

  window.addEventListener('pointermove', onPointerMove);
  window.addEventListener('pointerup', onPointerUp);
}

useGlobalHotkey([TdKeyName.Escape], () => {
  if (isOpen.value) {
    close();
  }
});
</script>

<template>
  <!-- Overlay mode -->
  <Teleport to="body">
    <Transition name="td-panel-fade">
      <div
        v-if="isOpen && mode === 'overlay'"
        class="td-panel-overlay"
        tabindex="-1"
        @keydown.escape.stop="close"
      >
        <div class="td-panel-overlay-header">
          <span class="td-panel-overlay-title">
            <component
              :is="titleIcon"
              v-if="titleIcon"
              :size="16"
              class="td-panel-title-icon"
            />
            <span class="td-panel-title-text">
              <span class="td-panel-title-stem">{{ titleParts.stem }}</span>
              <span
                v-if="titleParts.ext"
                class="td-panel-title-ext"
              >{{ titleParts.ext }}</span>
            </span>
          </span>
          <div class="td-panel-overlay-actions">
            <TdTooltip
              v-for="action in actions"
              :key="action.label"
              :text="action.label"
              placement="bottom"
            >
              <button
                type="button"
                class="td-panel-btn"
                :aria-label="action.label"
                @click="action.onClick"
              >
                <component
                  :is="action.icon"
                  v-if="action.icon"
                  :size="16"
                />
                <span v-else>{{ action.label }}</span>
              </button>
            </TdTooltip>
            <TdTooltip
              v-if="canSidePanel"
              text="Switch to side panel"
              placement="bottom"
            >
              <button
                type="button"
                class="td-panel-btn"
                aria-label="Switch to side panel"
                @click="toggleMode"
              >
                <Minimize :size="16" />
              </button>
            </TdTooltip>
            <TdTooltip
              text="Close"
              placement="bottom"
            >
              <button
                type="button"
                class="td-panel-btn"
                aria-label="Close"
                @click="close"
              >
                <X :size="16" />
              </button>
            </TdTooltip>
          </div>
        </div>
        <div class="td-panel-overlay-body">
          <component
            :is="panelComponent"
            v-bind="panelProps"
          />
        </div>
      </div>
    </Transition>
  </Teleport>

  <!-- Side panel mode -->
  <Transition name="td-panel-slide">
    <aside
      v-if="isOpen && mode === 'side'"
      class="td-side-panel"
      :style="panelWidth
        ? {
          width: `${panelWidth}px`,
          maxWidth: 'none',
        }
        : undefined"
    >
      <div
        class="td-side-panel-resize"
        @pointerdown="startResize"
      />
      <div class="td-side-panel-header">
        <span class="td-side-panel-title">
          <component
            :is="titleIcon"
            v-if="titleIcon"
            :size="15"
            class="td-panel-title-icon"
          />
          <span class="td-panel-title-text">
            <span class="td-panel-title-stem">{{ titleParts.stem }}</span>
            <span
              v-if="titleParts.ext"
              class="td-panel-title-ext"
            >{{ titleParts.ext }}</span>
          </span>
        </span>
        <div class="td-side-panel-actions">
          <TdTooltip
            v-for="action in actions"
            :key="action.label"
            :text="action.label"
            placement="bottom"
          >
            <button
              type="button"
              class="td-panel-btn"
              :aria-label="action.label"
              @click="action.onClick"
            >
              <component
                :is="action.icon"
                v-if="action.icon"
                :size="14"
              />
              <span v-else>{{ action.label }}</span>
            </button>
          </TdTooltip>
          <TdTooltip
            text="Expand to fullscreen"
            placement="bottom"
          >
            <button
              type="button"
              class="td-panel-btn"
              aria-label="Expand to fullscreen"
              @click="toggleMode"
            >
              <Maximize :size="14" />
            </button>
          </TdTooltip>
          <TdTooltip
            text="Close panel"
            placement="bottom"
          >
            <button
              type="button"
              class="td-panel-btn"
              aria-label="Close panel"
              @click="close"
            >
              <X :size="14" />
            </button>
          </TdTooltip>
        </div>
      </div>
      <div class="td-side-panel-body">
        <component
          :is="panelComponent"
          v-bind="panelProps"
        />
      </div>
    </aside>
  </Transition>
</template>

<style scoped>
/* Overlay mode */
.td-panel-overlay {
  position: fixed;
  inset: 0;
  z-index: var(--layer-td-modal);
  background: var(--color-td-bg);
  display: flex;
  flex-direction: column;
  outline: none;
}

.td-panel-overlay-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 12px 16px;
  border-bottom: 1px solid var(--color-td-line);
  flex-shrink: 0;
}

.td-panel-overlay-title {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
  flex: 1;
  font-size: 14px;
  font-weight: 600;
  color: var(--color-td-ink-2);
}

.td-panel-title-icon {
  flex-shrink: 0;
  color: var(--color-td-accent);
}

.td-panel-title-text {
  display: inline-flex;
  min-width: 0;
  overflow: hidden;
}

.td-panel-title-stem {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.td-panel-title-ext {
  flex-shrink: 0;
}

.td-panel-overlay-actions {
  display: flex;
  gap: 4px;
}

.td-panel-overlay-body {
  flex: 1;
  min-height: 0;
  overflow: auto;
}

.td-panel-overlay-body :deep(.td-knowledge-graph),
.td-side-panel :deep(.td-knowledge-graph) {
  min-height: 0;
  border: none;
  border-radius: 0;
}

/* Side panel mode */
.td-side-panel {
  position: relative;
  width: 50vw;
  max-width: 720px;
  min-width: 360px;
  border-left: 1px solid var(--color-td-line);
  background: var(--color-td-bg);
  display: flex;
  flex-direction: column;
  flex-shrink: 0;
  height: calc(100vh - var(--td-header-height));
  position: sticky;
  top: var(--td-header-height);
}

.td-side-panel-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 8px 12px;
  border-bottom: 1px solid var(--color-td-line);
  flex-shrink: 0;
}

.td-side-panel-title {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
  flex: 1;
  font-size: 13px;
  font-weight: 600;
  color: var(--color-td-ink-2);
}

.td-side-panel-actions {
  display: flex;
  gap: 2px;
}

.td-side-panel-body {
  flex: 1;
  min-height: 0;
  overflow: auto;
}

/* Shared button */
.td-panel-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 28px;
  height: 28px;
  padding: 0;
  border: none;
  border-radius: 6px;
  background: none;
  color: var(--color-td-ink-3);
  cursor: pointer;
}

.td-panel-btn:hover {
  background: var(--color-td-hover);
  color: var(--color-td-ink);
}

.td-side-panel-resize {
  position: absolute;
  left: -3px;
  top: 0;
  bottom: 0;
  width: 6px;
  cursor: ew-resize;
  z-index: 10;
}

.td-side-panel-resize:hover {
  background: var(--color-td-accent);
  opacity: 0.35;
}

/* Transitions */
.td-panel-fade-enter-active {
  transition: opacity var(--duration-td-open) var(--ease-td-out-quart);
}

.td-panel-fade-leave-active {
  transition: opacity var(--duration-td-fast) var(--ease-td-out-quart);
}

.td-panel-fade-enter-from,
.td-panel-fade-leave-to {
  opacity: 0;
}

.td-panel-slide-enter-active {
  overflow: hidden;
  transition:
    width var(--duration-td-open) var(--ease-td-out-quart),
    min-width var(--duration-td-open) var(--ease-td-out-quart),
    transform var(--duration-td-open) var(--ease-td-out-quart),
    opacity var(--duration-td-open) var(--ease-td-out-quart);
}

.td-panel-slide-leave-active {
  overflow: hidden;
  transition:
    width var(--duration-td-fast) var(--ease-td-out-quart),
    min-width var(--duration-td-fast) var(--ease-td-out-quart),
    transform var(--duration-td-fast) var(--ease-td-out-quart),
    opacity var(--duration-td-fast) var(--ease-td-out-quart);
}

.td-panel-slide-enter-from,
.td-panel-slide-leave-to {
  width: 0 !important;
  min-width: 0 !important;
  opacity: 0;
  transform: translateX(24px);
}
</style>
