import {
  type Component,
  type ComputedRef,
  type InjectionKey,
  computed,
  inject,
  markRaw,
  provide,
  readonly,
  ref,
  shallowRef,
  watch,
} from 'vue';
import {
  useCanSidePanel,
} from './useScreenBreakpoint';

export interface SidePanelAction {
  label: string;
  icon?: Component;
  onClick: () => void;
}

export interface SidePanelActions {
  open: (
    component: Component,
    options?: {
      props?: Record<string, unknown>;
      title?: string;
      titleIcon?: Component;
      actions?: SidePanelAction[];
      forceOverlay?: boolean;
    },
  ) => void;
  close: () => void;
  toggleMode: () => void;
  setTitle: (title: string) => void;
}

export type SidePanelContext = SidePanelState & SidePanelActions;

export interface SidePanelState {
  /** Whether the panel is visible */
  isOpen: Readonly<ReturnType<typeof ref<boolean>>>;
  /** 'side' renders beside content, 'overlay' renders fullscreen */
  mode: Readonly<ReturnType<typeof ref<'side' | 'overlay'>>>;
  /** Whether the viewport is wide enough for side-by-side mode */
  canSidePanel: Readonly<ReturnType<typeof useCanSidePanel>>;
  /** The component to render inside the panel */
  component: ComputedRef<Component | undefined>;
  /** Props to pass to the panel component */
  props: Readonly<ReturnType<typeof ref<Record<string, unknown>>>>;
  /** Panel title shown in the header */
  title: Readonly<ReturnType<typeof ref<string>>>;
  /** Optional icon shown to the left of the header title */
  titleIcon: ComputedRef<Component | undefined>;
  /** Custom action buttons rendered on the right side of the header */
  actions: ComputedRef<readonly SidePanelAction[]>;
}

const SIDE_PANEL_KEY: InjectionKey<SidePanelContext> = Symbol('side-panel');

export function provideSidePanel (): SidePanelContext {
  const isOpen = ref(false);
  const mode = ref<'side' | 'overlay'>('overlay');
  const component = shallowRef<Component | undefined>(undefined);
  const props = ref<Record<string, unknown>>({});
  const title = ref('');
  const titleIcon = shallowRef<Component | undefined>();
  const actions = shallowRef<SidePanelAction[]>([]);
  const canSidePanel = useCanSidePanel();

  function open (
    targetComponent: Component,
    options?: {
      props?: Record<string, unknown>;
      title?: string;
      titleIcon?: Component;
      actions?: SidePanelAction[];
      forceOverlay?: boolean;
    },
  ) {
    component.value = markRaw(targetComponent);
    props.value = options?.props ?? {};
    title.value = options?.title ?? '';
    titleIcon.value = options?.titleIcon
      ? markRaw(options.titleIcon)
      : undefined;
    actions.value = (options?.actions ?? []).map((action) => ({
      ...action,
      icon: action.icon ? markRaw(action.icon) : undefined,
    }));
    mode.value = options?.forceOverlay
      ? 'overlay'
      : canSidePanel.value
        ? 'side'
        : 'overlay';
    isOpen.value = true;
  }

  function close () {
    isOpen.value = false;
  }

  watch(canSidePanel, (canSide) => {
    if (!canSide && mode.value === 'side') {
      mode.value = 'overlay';
    }
  });

  function toggleMode () {
    if (!canSidePanel.value) {
      mode.value = 'overlay';

      return;
    }
    mode.value = mode.value === 'side' ? 'overlay' : 'side';
  }

  function setTitle (nextTitle: string) {
    title.value = nextTitle;
  }

  const context: SidePanelContext = {
    isOpen: readonly(isOpen),
    mode: readonly(mode),
    canSidePanel: readonly(canSidePanel),
    component: computed(() => component.value),
    props: readonly(props),
    title: readonly(title),
    titleIcon: computed(() => titleIcon.value),
    actions: computed(() => actions.value),
    open,
    close,
    toggleMode,
    setTitle,
  };

  provide(SIDE_PANEL_KEY, context);

  return context;
}

export function useSidePanel (): SidePanelContext {
  const context = inject(SIDE_PANEL_KEY);

  if (!context) {
    throw new Error(
      'useSidePanel must be used within a component that calls provideSidePanel',
    );
  }

  return context;
}
