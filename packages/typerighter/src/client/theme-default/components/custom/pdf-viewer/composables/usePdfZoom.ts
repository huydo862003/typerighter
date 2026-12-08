import {
  computed, ref,
} from 'vue';

const MIN_ZOOM = 0.5;
const MAX_ZOOM = 2.5;
const ZOOM_STEP = 0.1;

/**
 * Manage CSS-based zoom level (`0.5`-`2.5`) and `Ctrl`/`Meta` keyboard & wheel shortcuts for the PDF viewer
 */
export function usePdfZoom () {
  const zoom = ref(1);
  const zoomPercent = computed(() => `${Math.round(zoom.value * 100)}%`);

  /**
   * Increase zoom by one step (`10%`), clamped to `MAX_ZOOM`
   */
  function zoomIn () {
    zoom.value = Math.min(
      MAX_ZOOM,
      Number((zoom.value + ZOOM_STEP).toFixed(2)),
    );
  }

  /**
   * Decrease zoom by one step (`10%`), clamped to `MIN_ZOOM`
   */
  function zoomOut () {
    zoom.value = Math.max(
      MIN_ZOOM,
      Number((zoom.value - ZOOM_STEP).toFixed(2)),
    );
  }

  /**
   * Reset zoom back to `100%`
   */
  function zoomReset () {
    zoom.value = 1;
  }

  /**
   * Handle `Ctrl`/`Cmd` + `+`, `-`, and `0` keyboard zoom shortcuts when the viewer is focused
   */
  function onKeydown (event: KeyboardEvent) {
    if (!event.ctrlKey && !event.metaKey) return;

    if (event.key === '=' || event.key === '+') {
      event.preventDefault();
      zoomIn();
    } else if (event.key === '-') {
      event.preventDefault();
      zoomOut();
    } else if (event.key === '0') {
      event.preventDefault();
      zoomReset();
    }
  }

  /**
   * Handle `Ctrl`/`Cmd` + scroll wheel pinch-zoom gestures inside the viewer
   */
  function onWheel (event: WheelEvent) {
    if (!event.ctrlKey && !event.metaKey) return;

    event.preventDefault();
    if (event.deltaY < 0) {
      zoomIn();
    } else {
      zoomOut();
    }
  }

  return {
    zoom,
    zoomPercent,
    zoomIn,
    zoomOut,
    zoomReset,
    onKeydown,
    onWheel,
  };
}
