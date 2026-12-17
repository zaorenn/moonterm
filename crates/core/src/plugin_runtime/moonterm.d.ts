// Managed ambient declarations for plain TypeScript plugins.
type MoonTermPluginIcon =
  | "command"
  | "play"
  | "terminal"
  | "folder"
  | "link"
  | "clipboard"
  | "settings"
  | "info";

type MoonTermPluginInputValue = string | boolean;

type MoonTermPluginTextInput = {
  id: string;
  type: "text";
  label: string;
  placeholder?: string;
  defaultValue?: string;
  required?: boolean;
  maxLength?: number;
};

type MoonTermPluginSelectInput = {
  id: string;
  type: "select";
  label: string;
  placeholder?: string;
  defaultValue?: string;
  required?: boolean;
  options: Array<{
    value: string;
    label: string;
    keywords?: string[];
    status?: string;
  }>;
};

type MoonTermPluginSelectOption = {
  value: string;
  label: string;
  keywords?: string[];
  status?: string;
};

type MoonTermPluginPickInput<
  T extends Record<string, MoonTermPluginSetting> = Record<string, MoonTermPluginSetting>,
> = {
  id: string;
  type: "pick";
  label: string;
  placeholder?: string;
  defaultValue?: string;
  required?: boolean;
  loadOptions(request: {
    query: string;
    context: MoonTermPluginContext<T>;
  }): MoonTermPluginSelectOption[] | Promise<MoonTermPluginSelectOption[]>;
};

type MoonTermPluginConfirmInput = {
  id: string;
  type: "confirm";
  label: string;
  defaultValue?: boolean;
};

type MoonTermPluginInput<
  T extends Record<string, MoonTermPluginSetting> = Record<string, MoonTermPluginSetting>,
> =
  | MoonTermPluginTextInput
  | MoonTermPluginSelectInput
  | MoonTermPluginPickInput<T>
  | MoonTermPluginConfirmInput;

type MoonTermPluginToasts = {
  info(message: string): void;
  success(message: string): void;
  warning(message: string): void;
  error(message: string): void;
};

type MoonTermPluginJsonValue =
  | null
  | boolean
  | number
  | string
  | MoonTermPluginJsonValue[]
  | { [key: string]: MoonTermPluginJsonValue };

type MoonTermPluginStorage = {
  get<T = MoonTermPluginJsonValue>(key: string): Promise<T | undefined>;
  set(key: string, value: MoonTermPluginJsonValue): Promise<void>;
  delete(key: string): Promise<boolean>;
  clear(): Promise<void>;
};

type MoonTermPluginToggleSetting = {
  type: "toggle";
  title: string;
  description?: string;
  defaultValue?: boolean;
};

type MoonTermPluginTextSetting = {
  type: "text";
  title: string;
  description?: string;
  placeholder?: string;
  defaultValue?: string;
  maxLength?: number;
};

type MoonTermPluginSelectSetting = {
  type: "select";
  title: string;
  description?: string;
  defaultValue?: string;
  options: Array<{ value: string; label: string }>;
};

type MoonTermPluginSecretSetting = {
  type: "secret";
  title: string;
  description?: string;
  placeholder?: string;
  maxLength?: number;
};

type MoonTermPluginSetting =
  | MoonTermPluginToggleSetting
  | MoonTermPluginTextSetting
  | MoonTermPluginSelectSetting
  | MoonTermPluginSecretSetting;

type MoonTermPluginSettingValue<T extends MoonTermPluginSetting> =
  T extends MoonTermPluginToggleSetting ? boolean : string;

type MoonTermPluginSettings<
  T extends Record<string, MoonTermPluginSetting> = Record<string, MoonTermPluginSetting>,
> = {
  get<K extends keyof T & string>(key: K): MoonTermPluginSettingValue<T[K]> | undefined;
};

type MoonTermPluginContext<
  T extends Record<string, MoonTermPluginSetting> = Record<string, MoonTermPluginSetting>,
> = {
  readonly origin: {
    readonly windowId: string;
    readonly tabId?: string;
    readonly paneId?: string;
  };
  readonly workingDirectory?: string;
  readonly activeCommand?: string;
  readonly selectedText?: string;
  readonly selectedTextTruncated: boolean;
  readonly shell: string;
  readonly runtime: "native" | "tmux";
  readonly activeTab?: {
    readonly id: string;
    readonly index: number;
    readonly title: string;
    readonly paneCount: number;
  };
  readonly activePane?: {
    readonly id: string;
    readonly index: number;
    readonly kind: "terminal";
  };
  readonly platform: "macos" | "linux" | "windows";
  readonly appVersion: string;
  readonly settings: MoonTermPluginSettings<T>;
  readonly toasts: MoonTermPluginToasts;
  readonly signal: AbortSignal;
  readonly progress: {
    report(update: { message?: string; percentage?: number }): void;
  };
  /** Requires `"storage"` in plugin.json capabilities. */
  readonly storage: MoonTermPluginStorage;
  /** Requires `"storage"` in plugin.json capabilities. */
  readonly paths: {
    readonly dataDirectory: string;
    readonly cacheDirectory: string;
  };
};

type MoonTermUiGap = "none" | "small" | "medium" | "large";
type MoonTermUiAlignment = "start" | "center" | "end" | "stretch";
type MoonTermUiTone = "default" | "muted" | "success" | "danger";
type MoonTermUiTextVariant = "heading" | "body" | "caption" | "code";
type MoonTermUiButtonVariant = "secondary" | "primary" | "danger";

type MoonTermUiElement = { readonly __moontermUiElement?: never };
type MoonTermUiChild =
  | MoonTermUiElement
  | string
  | number
  | boolean
  | null
  | undefined
  | MoonTermUiChild[];
type MoonTermUiTextChild = string | number | MoonTermUiTextChild[];
type MoonTermUiKey = { key?: string | number };
type MoonTermUiContainerComponent<P> = (
  props: P & MoonTermUiKey & { children?: MoonTermUiChild },
) => MoonTermUiElement;
type MoonTermUiTextComponent<P> = (
  props: P & MoonTermUiKey & { children: MoonTermUiTextChild },
) => MoonTermUiElement;
type MoonTermUiLeafComponent<P> = (
  props: P & MoonTermUiKey & { children?: never },
) => MoonTermUiElement;

declare const MoonTermUI: {
  createElement(
    component: ((props: any) => MoonTermUiElement) | symbol,
    props: Record<string, unknown> | null,
    ...children: MoonTermUiChild[]
  ): MoonTermUiElement;
  readonly Fragment: symbol;
  readonly Column: MoonTermUiContainerComponent<{
    gap?: MoonTermUiGap;
    align?: MoonTermUiAlignment;
  }>;
  readonly Row: MoonTermUiContainerComponent<{
    gap?: MoonTermUiGap;
    align?: MoonTermUiAlignment;
  }>;
  readonly Text: MoonTermUiTextComponent<{
    variant?: MoonTermUiTextVariant;
    tone?: MoonTermUiTone;
  }>;
  readonly TextInput: MoonTermUiLeafComponent<{
    id: string;
    label?: string;
    placeholder?: string;
    value?: string;
    maxLength?: number;
    submit?: string;
    disabled?: boolean;
  }>;
  readonly TextArea: MoonTermUiLeafComponent<{
    id: string;
    label?: string;
    placeholder?: string;
    value?: string;
    maxLength?: number;
    rows?: number;
    submit?: string;
    disabled?: boolean;
  }>;
  readonly Select: MoonTermUiLeafComponent<{
    id: string;
    label?: string;
    placeholder?: string;
    value?: string;
    options: MoonTermPluginSelectOption[];
    action?: string;
    disabled?: boolean;
  }>;
  readonly List: MoonTermUiContainerComponent<{
    id: string;
    action?: string;
    selectedId?: string;
    searchPlaceholder?: string;
    filtering?: boolean;
    isLoading?: boolean;
  }>;
  readonly ListItem: MoonTermUiLeafComponent<{
    id: string;
    title: string;
    subtitle?: string;
    keywords?: string[];
    status?: string;
    payload?: string;
    action?: string;
    disabled?: boolean;
  }>;
  readonly EmptyState: MoonTermUiLeafComponent<{
    title: string;
    description?: string;
  }>;
  readonly Progress: MoonTermUiLeafComponent<{
    label?: string;
    value?: number;
  }>;
  readonly Button: MoonTermUiTextComponent<{
    id: string;
    action: string;
    payload?: string;
    variant?: MoonTermUiButtonVariant;
    disabled?: boolean;
  }>;
  readonly Checkbox: MoonTermUiTextComponent<{
    id: string;
    action: string;
    payload?: string;
    checked?: boolean;
    disabled?: boolean;
  }>;
  readonly Divider: MoonTermUiLeafComponent<Record<never, never>>;
  readonly Spacer: MoonTermUiLeafComponent<{ size?: MoonTermUiGap }>;
};

declare namespace JSX {
  type Element = MoonTermUiElement;
  interface ElementChildrenAttribute {
    children: {};
  }
}

type MoonTermPluginViewValue = string | boolean;
type MoonTermPluginViewAction = {
  readonly id: string;
  readonly controlId: string;
  readonly payload?: string;
  readonly value?: MoonTermPluginViewValue;
};

type MoonTermPluginView<
  T extends Record<string, MoonTermPluginSetting> = Record<string, MoonTermPluginSetting>,
> = {
  title: string;
  timeoutMs?: number;
  render(request: {
    params: Readonly<Record<string, MoonTermPluginJsonValue>>;
    context: MoonTermPluginContext<T>;
  }): MoonTermUiChild | Promise<MoonTermUiChild>;
  onAction?(request: {
    action: MoonTermPluginViewAction;
    values: Readonly<Record<string, MoonTermPluginViewValue>>;
    params: Readonly<Record<string, MoonTermPluginJsonValue>>;
    context: MoonTermPluginContext<T>;
  }): MoonTermPluginResult | Promise<MoonTermPluginResult>;
};

type MoonTermPluginTerminalTarget =
  | "origin"
  | "active"
  /** Exact IDs are scoped to the MoonTerm window that delivered the invocation. */
  | { windowId: string; tabId?: string; paneId?: string };

type MoonTermPluginTerminalLaunch =
  | { type: "shell"; command: string }
  | { type: "program"; program: string; args?: string[] };

type MoonTermPluginAction =
  /** @deprecated Use terminal.sendText or terminal.open for explicit behavior. */
  | { type: "terminal.run"; command: string; workingDirectory?: string }
  | {
      type: "terminal.sendText";
      text: string;
      submit?: boolean;
      target?: MoonTermPluginTerminalTarget;
    }
  | {
      type: "terminal.open";
      location?: "tab" | "splitRight" | "splitDown" | "window";
      workingDirectory?: string;
      launch?: MoonTermPluginTerminalLaunch;
      target?: MoonTermPluginTerminalTarget;
      /** Restores prior focus for tabs/splits. New OS windows receive focus. */
      focus?: boolean;
    }
  | { type: "moonterm.command"; command: string }
  | { type: "clipboard.write"; text: string }
  | { type: "url.open"; url: string }
  /** Requires `"native-ui"` in plugin.json capabilities. */
  | {
      type: "view.open";
      view: string;
      target?: "modal" | "commandPalette";
      params?: Record<string, MoonTermPluginJsonValue>;
    }
  | {
      type: "view.replace";
      view: string;
      params?: Record<string, MoonTermPluginJsonValue>;
    }
  | { type: "view.close" }
  | {
      type: "toast";
      level: "info" | "success" | "warning" | "error";
      message: string;
    };

type MoonTermPluginResult =
  | void
  | MoonTermPluginAction
  | MoonTermPluginAction[]
  | { actions: MoonTermPluginAction[] };

type MoonTermPluginEvent =
  | { readonly type: "terminal.ready" }
  | {
      readonly type: "tab.activated";
      readonly previousTabIndex?: number;
      readonly previousTabId?: string;
    }
  | { readonly type: "pane.activated"; readonly previousPaneId?: string }
  | { readonly type: "tab.created"; readonly tabId: string }
  | { readonly type: "tab.closed"; readonly tabId: string }
  | { readonly type: "terminal.bell" }
  | {
      readonly type: "workingDirectory.changed";
      readonly previousWorkingDirectory?: string;
      readonly workingDirectory?: string;
    }
  | {
      readonly type: "command.started";
      readonly command?: string;
    }
  | {
      readonly type: "command.finished";
      readonly command?: string;
      readonly exitCode?: number;
      readonly durationMs?: number;
    };

type MoonTermPluginEvents<
  T extends Record<string, MoonTermPluginSetting> = Record<string, MoonTermPluginSetting>,
> = {
  readonly [K in MoonTermPluginEvent["type"]]?: (request: {
    readonly event: Extract<MoonTermPluginEvent, { type: K }>;
    readonly context: MoonTermPluginContext<T>;
  }) => MoonTermPluginResult | Promise<MoonTermPluginResult>;
};

type MoonTermPluginCommand<
  T extends Record<string, MoonTermPluginSetting> = Record<string, MoonTermPluginSetting>,
> = {
  id: string;
  title: string;
  /**
   * Surfaces that list this command. Defaults to `["commandPalette"]`.
   * Context menus are currently available on Linux and Windows.
   */
  placements?: (
    | "commandPalette"
    | "terminalContextMenu"
    | "tabContextMenu"
  )[];
  keywords?: string[];
  status?: string;
  enabled?: boolean;
  disabledReason?: string;
  icon?: MoonTermPluginIcon;
  inputs?: MoonTermPluginInput<T>[];
  when?: {
    hasSelection?: boolean;
    hasWorkingDirectory?: boolean;
    runtimes?: ("native" | "tmux")[];
    platforms?: ("macos" | "linux" | "windows")[];
  };
  timeoutMs?: number;
  run(request: {
    inputs: Record<string, MoonTermPluginInputValue>;
    context: MoonTermPluginContext<T>;
  }): MoonTermPluginResult | Promise<MoonTermPluginResult>;
};

type MoonTermPlugin<
  T extends Record<string, MoonTermPluginSetting> = Record<string, MoonTermPluginSetting>,
> = {
  settings?: T;
  commands: MoonTermPluginCommand<T>[];
  events?: MoonTermPluginEvents<T>;
  /** Requires `"native-ui"` in plugin.json capabilities. */
  views?: Record<string, MoonTermPluginView<T>>;
};

declare function definePlugin<const T extends Record<string, MoonTermPluginSetting>>(
  plugin: MoonTermPlugin<T>,
): MoonTermPlugin<T>;
