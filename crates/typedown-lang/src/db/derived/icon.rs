use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

use typedown_incremental::query_derived;

use crate::db::TypedownDatabase;
use crate::db::derived::get_builtin_typs::get_icon_typ;
use crate::db::types::{LazyTyp, TdProductTyp};

pub struct IconEntry {
  pub name: &'static str,
  pub lucide_name: &'static str,
  pub emoji: &'static str,
}

static EMOJI_MAP: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
  ICON_ENTRIES
    .iter()
    .map(|entry| (entry.name, entry.emoji))
    .collect()
});

/// Look up a Unicode emoji by shortcode name
pub fn lookup_emoji(name: &str) -> Option<&'static str> {
  EMOJI_MAP.get(name).copied()
}

pub static ICON_ENTRIES: &[IconEntry] = &[
  // Documents
  IconEntry {
    name: "document",
    lucide_name: "file-text",
    emoji: "📄",
  },
  IconEntry {
    name: "page",
    lucide_name: "file",
    emoji: "📃",
  },
  IconEntry {
    name: "notebook",
    lucide_name: "notebook",
    emoji: "📓",
  },
  IconEntry {
    name: "article",
    lucide_name: "newspaper",
    emoji: "📰",
  },
  IconEntry {
    name: "scroll",
    lucide_name: "scroll",
    emoji: "📜",
  },
  IconEntry {
    name: "book",
    lucide_name: "book-open",
    emoji: "📖",
  },
  IconEntry {
    name: "book_marked",
    lucide_name: "book-marked",
    emoji: "📕",
  },
  IconEntry {
    name: "clipboard",
    lucide_name: "clipboard",
    emoji: "📋",
  },
  IconEntry {
    name: "note",
    lucide_name: "sticky-note",
    emoji: "🗒️",
  },
  IconEntry {
    name: "file_code",
    lucide_name: "file-code",
    emoji: "📝",
  },
  // Folders & Organization
  IconEntry {
    name: "folder",
    lucide_name: "folder",
    emoji: "📁",
  },
  IconEntry {
    name: "archive",
    lucide_name: "archive",
    emoji: "🗄️",
  },
  IconEntry {
    name: "container",
    lucide_name: "box",
    emoji: "📦",
  },
  IconEntry {
    name: "package",
    lucide_name: "package",
    emoji: "📦",
  },
  IconEntry {
    name: "briefcase",
    lucide_name: "briefcase",
    emoji: "💼",
  },
  IconEntry {
    name: "inbox",
    lucide_name: "inbox",
    emoji: "📥",
  },
  IconEntry {
    name: "layers",
    lucide_name: "layers",
    emoji: "🗂️",
  },
  IconEntry {
    name: "library",
    lucide_name: "library",
    emoji: "📚",
  },
  // Communication
  IconEntry {
    name: "mail",
    lucide_name: "mail",
    emoji: "✉️",
  },
  IconEntry {
    name: "message",
    lucide_name: "message-circle",
    emoji: "💬",
  },
  IconEntry {
    name: "megaphone",
    lucide_name: "megaphone",
    emoji: "📣",
  },
  IconEntry {
    name: "bell",
    lucide_name: "bell",
    emoji: "🔔",
  },
  IconEntry {
    name: "phone",
    lucide_name: "phone",
    emoji: "📞",
  },
  IconEntry {
    name: "radio",
    lucide_name: "radio",
    emoji: "📻",
  },
  IconEntry {
    name: "send",
    lucide_name: "send",
    emoji: "📤",
  },
  // People
  IconEntry {
    name: "user",
    lucide_name: "user",
    emoji: "👤",
  },
  IconEntry {
    name: "users",
    lucide_name: "users",
    emoji: "👥",
  },
  IconEntry {
    name: "contact",
    lucide_name: "contact",
    emoji: "📇",
  },
  IconEntry {
    name: "hand",
    lucide_name: "hand",
    emoji: "✋",
  },
  // Nature
  IconEntry {
    name: "leaf",
    lucide_name: "leaf",
    emoji: "🍃",
  },
  IconEntry {
    name: "flower",
    lucide_name: "flower-2",
    emoji: "🌸",
  },
  IconEntry {
    name: "tree",
    lucide_name: "tree-pine",
    emoji: "🌲",
  },
  IconEntry {
    name: "sun",
    lucide_name: "sun",
    emoji: "☀️",
  },
  IconEntry {
    name: "moon",
    lucide_name: "moon",
    emoji: "🌙",
  },
  IconEntry {
    name: "cloud",
    lucide_name: "cloud",
    emoji: "☁️",
  },
  IconEntry {
    name: "mountain",
    lucide_name: "mountain",
    emoji: "⛰️",
  },
  IconEntry {
    name: "waves",
    lucide_name: "waves",
    emoji: "🌊",
  },
  IconEntry {
    name: "snowflake",
    lucide_name: "snowflake",
    emoji: "❄️",
  },
  IconEntry {
    name: "flame",
    lucide_name: "flame",
    emoji: "🔥",
  },
  IconEntry {
    name: "droplet",
    lucide_name: "droplet",
    emoji: "💧",
  },
  // Science & Tech
  IconEntry {
    name: "flask",
    lucide_name: "flask-conical",
    emoji: "🧪",
  },
  IconEntry {
    name: "atom",
    lucide_name: "atom",
    emoji: "⚛️",
  },
  IconEntry {
    name: "cpu",
    lucide_name: "cpu",
    emoji: "🖥️",
  },
  IconEntry {
    name: "code",
    lucide_name: "code",
    emoji: "💻",
  },
  IconEntry {
    name: "terminal",
    lucide_name: "terminal",
    emoji: "🖳",
  },
  IconEntry {
    name: "database",
    lucide_name: "database",
    emoji: "🗃️",
  },
  IconEntry {
    name: "server",
    lucide_name: "server",
    emoji: "🖧",
  },
  IconEntry {
    name: "bug",
    lucide_name: "bug",
    emoji: "🐛",
  },
  IconEntry {
    name: "circuit",
    lucide_name: "circuit-board",
    emoji: "🔌",
  },
  IconEntry {
    name: "binary",
    lucide_name: "binary",
    emoji: "🔢",
  },
  // Creative
  IconEntry {
    name: "palette",
    lucide_name: "palette",
    emoji: "🎨",
  },
  IconEntry {
    name: "pen",
    lucide_name: "pen",
    emoji: "🖊️",
  },
  IconEntry {
    name: "brush",
    lucide_name: "paintbrush",
    emoji: "🖌️",
  },
  IconEntry {
    name: "camera",
    lucide_name: "camera",
    emoji: "📷",
  },
  IconEntry {
    name: "music",
    lucide_name: "music",
    emoji: "🎵",
  },
  IconEntry {
    name: "film",
    lucide_name: "film",
    emoji: "🎬",
  },
  IconEntry {
    name: "image",
    lucide_name: "image",
    emoji: "🖼️",
  },
  IconEntry {
    name: "mic",
    lucide_name: "mic",
    emoji: "🎤",
  },
  IconEntry {
    name: "headphones",
    lucide_name: "headphones",
    emoji: "🎧",
  },
  // Status & Emotion
  IconEntry {
    name: "heart",
    lucide_name: "heart",
    emoji: "❤️",
  },
  IconEntry {
    name: "star",
    lucide_name: "star",
    emoji: "⭐",
  },
  IconEntry {
    name: "flag",
    lucide_name: "flag",
    emoji: "🚩",
  },
  IconEntry {
    name: "trophy",
    lucide_name: "trophy",
    emoji: "🏆",
  },
  IconEntry {
    name: "target",
    lucide_name: "target",
    emoji: "🎯",
  },
  IconEntry {
    name: "bookmark",
    lucide_name: "bookmark",
    emoji: "🔖",
  },
  IconEntry {
    name: "thumbs_up",
    lucide_name: "thumbs-up",
    emoji: "👍",
  },
  IconEntry {
    name: "check",
    lucide_name: "circle-check",
    emoji: "✅",
  },
  IconEntry {
    name: "alert",
    lucide_name: "triangle-alert",
    emoji: "⚠️",
  },
  IconEntry {
    name: "info",
    lucide_name: "info",
    emoji: "ℹ️",
  },
  IconEntry {
    name: "sparkles",
    lucide_name: "sparkles",
    emoji: "✨",
  },
  IconEntry {
    name: "crown",
    lucide_name: "crown",
    emoji: "👑",
  },
  // Abstract & Shapes
  IconEntry {
    name: "circle",
    lucide_name: "circle",
    emoji: "⭕",
  },
  IconEntry {
    name: "square",
    lucide_name: "square",
    emoji: "🟦",
  },
  IconEntry {
    name: "diamond",
    lucide_name: "diamond",
    emoji: "💎",
  },
  IconEntry {
    name: "hexagon",
    lucide_name: "hexagon",
    emoji: "⬡",
  },
  IconEntry {
    name: "triangle",
    lucide_name: "triangle",
    emoji: "🔺",
  },
  IconEntry {
    name: "zap",
    lucide_name: "zap",
    emoji: "⚡",
  },
  IconEntry {
    name: "hash",
    lucide_name: "hash",
    emoji: "#️⃣",
  },
  IconEntry {
    name: "at_sign",
    lucide_name: "at-sign",
    emoji: "📧",
  },
  IconEntry {
    name: "infinity",
    lucide_name: "infinity",
    emoji: "♾️",
  },
  // Navigation & Travel
  IconEntry {
    name: "compass",
    lucide_name: "compass",
    emoji: "🧭",
  },
  IconEntry {
    name: "map",
    lucide_name: "map",
    emoji: "🗺️",
  },
  IconEntry {
    name: "globe",
    lucide_name: "globe",
    emoji: "🌐",
  },
  IconEntry {
    name: "home",
    lucide_name: "house",
    emoji: "🏠",
  },
  IconEntry {
    name: "rocket",
    lucide_name: "rocket",
    emoji: "🚀",
  },
  IconEntry {
    name: "plane",
    lucide_name: "plane",
    emoji: "✈️",
  },
  IconEntry {
    name: "car",
    lucide_name: "car",
    emoji: "🚗",
  },
  IconEntry {
    name: "ship",
    lucide_name: "ship",
    emoji: "🚢",
  },
  IconEntry {
    name: "signpost",
    lucide_name: "signpost",
    emoji: "🪧",
  },
  // Time & Calendar
  IconEntry {
    name: "clock",
    lucide_name: "clock",
    emoji: "🕐",
  },
  IconEntry {
    name: "calendar",
    lucide_name: "calendar",
    emoji: "📅",
  },
  IconEntry {
    name: "timer",
    lucide_name: "timer",
    emoji: "⏱️",
  },
  IconEntry {
    name: "hourglass",
    lucide_name: "hourglass",
    emoji: "⏳",
  },
  // Tools & Objects
  IconEntry {
    name: "wrench",
    lucide_name: "wrench",
    emoji: "🔧",
  },
  IconEntry {
    name: "hammer",
    lucide_name: "hammer",
    emoji: "🔨",
  },
  IconEntry {
    name: "key",
    lucide_name: "key",
    emoji: "🔑",
  },
  IconEntry {
    name: "keyboard",
    lucide_name: "keyboard",
    emoji: "⌨️",
  },
  IconEntry {
    name: "lock",
    lucide_name: "lock",
    emoji: "🔒",
  },
  IconEntry {
    name: "shield",
    lucide_name: "shield",
    emoji: "🛡️",
  },
  IconEntry {
    name: "link",
    lucide_name: "link",
    emoji: "🔗",
  },
  IconEntry {
    name: "magnet",
    lucide_name: "magnet",
    emoji: "🧲",
  },
  IconEntry {
    name: "scissors",
    lucide_name: "scissors",
    emoji: "✂️",
  },
  IconEntry {
    name: "lightbulb",
    lucide_name: "lightbulb",
    emoji: "💡",
  },
  IconEntry {
    name: "glasses",
    lucide_name: "glasses",
    emoji: "👓",
  },
  // Data & Charts
  IconEntry {
    name: "chart",
    lucide_name: "chart-bar",
    emoji: "📊",
  },
  IconEntry {
    name: "pie_chart",
    lucide_name: "chart-pie",
    emoji: "🥧",
  },
  IconEntry {
    name: "trending",
    lucide_name: "trending-up",
    emoji: "📈",
  },
  IconEntry {
    name: "table",
    lucide_name: "table",
    emoji: "📋",
  },
  IconEntry {
    name: "kanban",
    lucide_name: "kanban",
    emoji: "📌",
  },
  // Education
  IconEntry {
    name: "graduation",
    lucide_name: "graduation-cap",
    emoji: "🎓",
  },
  IconEntry {
    name: "school",
    lucide_name: "school",
    emoji: "🏫",
  },
  IconEntry {
    name: "pencil",
    lucide_name: "pencil",
    emoji: "✏️",
  },
  // Food & Drink
  IconEntry {
    name: "coffee",
    lucide_name: "coffee",
    emoji: "☕",
  },
  IconEntry {
    name: "pizza",
    lucide_name: "pizza",
    emoji: "🍕",
  },
  IconEntry {
    name: "apple",
    lucide_name: "apple",
    emoji: "🍎",
  },
  // Misc
  IconEntry {
    name: "gift",
    lucide_name: "gift",
    emoji: "🎁",
  },
  IconEntry {
    name: "puzzle",
    lucide_name: "puzzle",
    emoji: "🧩",
  },
  IconEntry {
    name: "gamepad",
    lucide_name: "gamepad-2",
    emoji: "🎮",
  },
  IconEntry {
    name: "ticket",
    lucide_name: "ticket",
    emoji: "🎫",
  },
  IconEntry {
    name: "tag",
    lucide_name: "tag",
    emoji: "🏷️",
  },
  IconEntry {
    name: "pin",
    lucide_name: "pin",
    emoji: "📌",
  },
  IconEntry {
    name: "trash",
    lucide_name: "trash-2",
    emoji: "🗑️",
  },
  IconEntry {
    name: "wand",
    lucide_name: "wand-sparkles",
    emoji: "🪄",
  },
  IconEntry {
    name: "eye",
    lucide_name: "eye",
    emoji: "👁️",
  },
  IconEntry {
    name: "search",
    lucide_name: "search",
    emoji: "🔍",
  },
  IconEntry {
    name: "settings",
    lucide_name: "settings",
    emoji: "⚙️",
  },
  // Arrows & Direction
  IconEntry {
    name: "arrow_left",
    lucide_name: "arrow-left",
    emoji: "⬅️",
  },
  IconEntry {
    name: "arrow_right",
    lucide_name: "arrow-right",
    emoji: "➡️",
  },
  IconEntry {
    name: "arrow_up",
    lucide_name: "arrow-up",
    emoji: "⬆️",
  },
  IconEntry {
    name: "arrow_down",
    lucide_name: "arrow-down",
    emoji: "⬇️",
  },
  IconEntry {
    name: "arrow_left_right",
    lucide_name: "arrow-left-right",
    emoji: "↔️",
  },
  IconEntry {
    name: "arrow_up_down",
    lucide_name: "arrow-up-down",
    emoji: "↕️",
  },
  IconEntry {
    name: "chevron_left",
    lucide_name: "chevron-left",
    emoji: "◀️",
  },
  IconEntry {
    name: "chevron_right",
    lucide_name: "chevron-right",
    emoji: "▶️",
  },
  IconEntry {
    name: "chevron_up",
    lucide_name: "chevron-up",
    emoji: "🔼",
  },
  IconEntry {
    name: "chevron_down",
    lucide_name: "chevron-down",
    emoji: "🔽",
  },
  IconEntry {
    name: "external_link",
    lucide_name: "external-link",
    emoji: "🔗",
  },
  IconEntry {
    name: "move",
    lucide_name: "move",
    emoji: "↗️",
  },
  IconEntry {
    name: "refresh",
    lucide_name: "refresh-cw",
    emoji: "🔄",
  },
  IconEntry {
    name: "rotate",
    lucide_name: "rotate-cw",
    emoji: "🔃",
  },
  // Actions
  IconEntry {
    name: "plus",
    lucide_name: "plus",
    emoji: "➕",
  },
  IconEntry {
    name: "minus",
    lucide_name: "minus",
    emoji: "➖",
  },
  IconEntry {
    name: "x",
    lucide_name: "x",
    emoji: "❌",
  },
  IconEntry {
    name: "edit",
    lucide_name: "pencil-line",
    emoji: "✏️",
  },
  IconEntry {
    name: "save",
    lucide_name: "save",
    emoji: "💾",
  },
  IconEntry {
    name: "download",
    lucide_name: "download",
    emoji: "⬇️",
  },
  IconEntry {
    name: "upload",
    lucide_name: "upload",
    emoji: "⬆️",
  },
  IconEntry {
    name: "share",
    lucide_name: "share-2",
    emoji: "🔗",
  },
  IconEntry {
    name: "copy",
    lucide_name: "copy",
    emoji: "📋",
  },
  IconEntry {
    name: "print",
    lucide_name: "printer",
    emoji: "🖨️",
  },
  IconEntry {
    name: "filter",
    lucide_name: "filter",
    emoji: "🔽",
  },
  IconEntry {
    name: "sort",
    lucide_name: "arrow-up-down",
    emoji: "↕️",
  },
  IconEntry {
    name: "undo",
    lucide_name: "undo-2",
    emoji: "↩️",
  },
  IconEntry {
    name: "redo",
    lucide_name: "redo-2",
    emoji: "↪️",
  },
  IconEntry {
    name: "log_in",
    lucide_name: "log-in",
    emoji: "🔑",
  },
  IconEntry {
    name: "log_out",
    lucide_name: "log-out",
    emoji: "🚪",
  },
  // Media
  IconEntry {
    name: "play",
    lucide_name: "play",
    emoji: "▶️",
  },
  IconEntry {
    name: "pause",
    lucide_name: "pause",
    emoji: "⏸️",
  },
  IconEntry {
    name: "stop",
    lucide_name: "square",
    emoji: "⏹️",
  },
  IconEntry {
    name: "volume",
    lucide_name: "volume-2",
    emoji: "🔊",
  },
  // Layout
  IconEntry {
    name: "list",
    lucide_name: "list",
    emoji: "📃",
  },
  IconEntry {
    name: "grid",
    lucide_name: "layout-grid",
    emoji: "🔲",
  },
  IconEntry {
    name: "sidebar",
    lucide_name: "panel-left",
    emoji: "📐",
  },
  IconEntry {
    name: "menu",
    lucide_name: "menu",
    emoji: "☰",
  },
  IconEntry {
    name: "more",
    lucide_name: "more-horizontal",
    emoji: "⋯",
  },
  IconEntry {
    name: "maximize",
    lucide_name: "maximize-2",
    emoji: "🔲",
  },
  IconEntry {
    name: "minimize",
    lucide_name: "minimize-2",
    emoji: "🔳",
  },
  // Status (semantic)
  IconEntry {
    name: "success",
    lucide_name: "circle-check",
    emoji: "✅",
  },
  IconEntry {
    name: "warning",
    lucide_name: "triangle-alert",
    emoji: "⚠️",
  },
  IconEntry {
    name: "error",
    lucide_name: "x-circle",
    emoji: "❌",
  },
  IconEntry {
    name: "help",
    lucide_name: "circle-help",
    emoji: "❓",
  },
  IconEntry {
    name: "loading",
    lucide_name: "loader",
    emoji: "⏳",
  },
  // Combat & Gaming
  IconEntry {
    name: "sword",
    lucide_name: "sword",
    emoji: "⚔️",
  },
  IconEntry {
    name: "swords",
    lucide_name: "swords",
    emoji: "⚔️",
  },
  IconEntry {
    name: "crosshair",
    lucide_name: "crosshair",
    emoji: "🎯",
  },
  IconEntry {
    name: "skull",
    lucide_name: "skull",
    emoji: "💀",
  },
  // Connectivity
  IconEntry {
    name: "wifi",
    lucide_name: "wifi",
    emoji: "📶",
  },
  IconEntry {
    name: "bluetooth",
    lucide_name: "bluetooth",
    emoji: "🔵",
  },
  IconEntry {
    name: "power",
    lucide_name: "power",
    emoji: "🔌",
  },
  // New emoji entries
  IconEntry {
    name: "smile",
    lucide_name: "smile",
    emoji: "😊",
  },
  IconEntry {
    name: "laugh",
    lucide_name: "laugh",
    emoji: "😂",
  },
  IconEntry {
    name: "thinking",
    lucide_name: "brain",
    emoji: "🤔",
  },
  IconEntry {
    name: "thumbs_down",
    lucide_name: "thumbs-down",
    emoji: "👎",
  },
  IconEntry {
    name: "wave",
    lucide_name: "hand",
    emoji: "👋",
  },
  IconEntry {
    name: "clap",
    lucide_name: "hand-metal",
    emoji: "👏",
  },
  IconEntry {
    name: "fire",
    lucide_name: "flame",
    emoji: "🔥",
  },
  IconEntry {
    name: "hundred",
    lucide_name: "percent",
    emoji: "💯",
  },
  IconEntry {
    name: "warning_sign",
    lucide_name: "triangle-alert",
    emoji: "⚠️",
  },
  IconEntry {
    name: "construction",
    lucide_name: "construction",
    emoji: "🚧",
  },
  IconEntry {
    name: "tada",
    lucide_name: "party-popper",
    emoji: "🎉",
  },
  IconEntry {
    name: "party",
    lucide_name: "party-popper",
    emoji: "🥳",
  },
  IconEntry {
    name: "eyes",
    lucide_name: "scan-eye",
    emoji: "👀",
  },
  IconEntry {
    name: "brain",
    lucide_name: "brain",
    emoji: "🧠",
  },
  IconEntry {
    name: "memo",
    lucide_name: "notebook-pen",
    emoji: "📝",
  },
  IconEntry {
    name: "bulb",
    lucide_name: "lightbulb",
    emoji: "💡",
  },
  IconEntry {
    name: "money",
    lucide_name: "banknote",
    emoji: "💰",
  },
  IconEntry {
    name: "gem",
    lucide_name: "gem",
    emoji: "💎",
  },
  IconEntry {
    name: "skull_crossbones",
    lucide_name: "skull",
    emoji: "☠️",
  },
  IconEntry {
    name: "ghost",
    lucide_name: "ghost",
    emoji: "👻",
  },
  IconEntry {
    name: "robot",
    lucide_name: "bot",
    emoji: "🤖",
  },
  IconEntry {
    name: "unicorn",
    lucide_name: "horse",
    emoji: "🦄",
  },
  IconEntry {
    name: "rainbow",
    lucide_name: "rainbow",
    emoji: "🌈",
  },
  IconEntry {
    name: "earth",
    lucide_name: "earth",
    emoji: "🌍",
  },
  IconEntry {
    name: "tornado",
    lucide_name: "tornado",
    emoji: "🌪️",
  },
  IconEntry {
    name: "comet",
    lucide_name: "sparkle",
    emoji: "☄️",
  },
  IconEntry {
    name: "pill",
    lucide_name: "pill",
    emoji: "💊",
  },
  IconEntry {
    name: "dna",
    lucide_name: "dna",
    emoji: "🧬",
  },
  IconEntry {
    name: "microbe",
    lucide_name: "bug",
    emoji: "🦠",
  },
  IconEntry {
    name: "seedling",
    lucide_name: "sprout",
    emoji: "🌱",
  },
  IconEntry {
    name: "cactus",
    lucide_name: "tree-palm",
    emoji: "🌵",
  },
  IconEntry {
    name: "mushroom",
    lucide_name: "cloud-fog",
    emoji: "🍄",
  },
  IconEntry {
    name: "cherry",
    lucide_name: "cherry",
    emoji: "🍒",
  },
  IconEntry {
    name: "hot_pepper",
    lucide_name: "flame",
    emoji: "🌶️",
  },
  IconEntry {
    name: "beer",
    lucide_name: "beer",
    emoji: "🍺",
  },
  IconEntry {
    name: "wine",
    lucide_name: "wine",
    emoji: "🍷",
  },
  IconEntry {
    name: "cake",
    lucide_name: "cake",
    emoji: "🎂",
  },
  IconEntry {
    name: "ice_cream",
    lucide_name: "ice-cream-cone",
    emoji: "🍦",
  },
  IconEntry {
    name: "popcorn",
    lucide_name: "popcorn",
    emoji: "🍿",
  },
  IconEntry {
    name: "sushi",
    lucide_name: "fish",
    emoji: "🍣",
  },
  IconEntry {
    name: "taco",
    lucide_name: "sandwich",
    emoji: "🌮",
  },
  IconEntry {
    name: "egg",
    lucide_name: "egg",
    emoji: "🥚",
  },
  IconEntry {
    name: "bread",
    lucide_name: "croissant",
    emoji: "🍞",
  },
  IconEntry {
    name: "cheese",
    lucide_name: "triangle",
    emoji: "🧀",
  },
  IconEntry {
    name: "meat",
    lucide_name: "beef",
    emoji: "🥩",
  },
  IconEntry {
    name: "salad",
    lucide_name: "salad",
    emoji: "🥗",
  },
  IconEntry {
    name: "cookie",
    lucide_name: "cookie",
    emoji: "🍪",
  },
  IconEntry {
    name: "chocolate",
    lucide_name: "candy",
    emoji: "🍫",
  },
  IconEntry {
    name: "candy",
    lucide_name: "candy",
    emoji: "🍬",
  },
  IconEntry {
    name: "lollipop",
    lucide_name: "lollipop",
    emoji: "🍭",
  },
  // Animals
  IconEntry {
    name: "dog",
    lucide_name: "dog",
    emoji: "🐶",
  },
  IconEntry {
    name: "cat",
    lucide_name: "cat",
    emoji: "🐱",
  },
  IconEntry {
    name: "bird",
    lucide_name: "bird",
    emoji: "🐦",
  },
  IconEntry {
    name: "fish",
    lucide_name: "fish",
    emoji: "🐟",
  },
  IconEntry {
    name: "butterfly",
    lucide_name: "bug",
    emoji: "🦋",
  },
  IconEntry {
    name: "turtle",
    lucide_name: "turtle",
    emoji: "🐢",
  },
  IconEntry {
    name: "snake",
    lucide_name: "squiggle",
    emoji: "🐍",
  },
  IconEntry {
    name: "fox",
    lucide_name: "dog",
    emoji: "🦊",
  },
  IconEntry {
    name: "bear",
    lucide_name: "paw-print",
    emoji: "🐻",
  },
  IconEntry {
    name: "penguin",
    lucide_name: "bird",
    emoji: "🐧",
  },
  IconEntry {
    name: "whale",
    lucide_name: "fish",
    emoji: "🐳",
  },
  IconEntry {
    name: "dolphin",
    lucide_name: "fish",
    emoji: "🐬",
  },
  IconEntry {
    name: "octopus",
    lucide_name: "fish",
    emoji: "🐙",
  },
  IconEntry {
    name: "bee",
    lucide_name: "bug",
    emoji: "🐝",
  },
  IconEntry {
    name: "ant",
    lucide_name: "bug",
    emoji: "🐜",
  },
  IconEntry {
    name: "spider",
    lucide_name: "bug",
    emoji: "🕷️",
  },
  IconEntry {
    name: "frog",
    lucide_name: "frog",
    emoji: "🐸",
  },
  IconEntry {
    name: "monkey",
    lucide_name: "paw-print",
    emoji: "🐵",
  },
  IconEntry {
    name: "pig",
    lucide_name: "paw-print",
    emoji: "🐷",
  },
  IconEntry {
    name: "cow",
    lucide_name: "paw-print",
    emoji: "🐮",
  },
  IconEntry {
    name: "horse",
    lucide_name: "horse",
    emoji: "🐴",
  },
  IconEntry {
    name: "chicken",
    lucide_name: "bird",
    emoji: "🐔",
  },
  IconEntry {
    name: "duck",
    lucide_name: "bird",
    emoji: "🦆",
  },
  IconEntry {
    name: "eagle",
    lucide_name: "bird",
    emoji: "🦅",
  },
  IconEntry {
    name: "owl",
    lucide_name: "bird",
    emoji: "🦉",
  },
  IconEntry {
    name: "bat",
    lucide_name: "bat",
    emoji: "🦇",
  },
  IconEntry {
    name: "scorpion",
    lucide_name: "bug",
    emoji: "🦂",
  },
  IconEntry {
    name: "crab",
    lucide_name: "fish",
    emoji: "🦀",
  },
  IconEntry {
    name: "shrimp",
    lucide_name: "fish",
    emoji: "🦐",
  },
  IconEntry {
    name: "squid",
    lucide_name: "fish",
    emoji: "🦑",
  },
  // Faces & emotions
  IconEntry {
    name: "cry",
    lucide_name: "frown",
    emoji: "😢",
  },
  IconEntry {
    name: "angry",
    lucide_name: "angry",
    emoji: "😠",
  },
  IconEntry {
    name: "confused",
    lucide_name: "circle-help",
    emoji: "😕",
  },
  IconEntry {
    name: "cool",
    lucide_name: "smile",
    emoji: "😎",
  },
  IconEntry {
    name: "nerd",
    lucide_name: "glasses",
    emoji: "🤓",
  },
  IconEntry {
    name: "sick",
    lucide_name: "thermometer",
    emoji: "🤒",
  },
  IconEntry {
    name: "dizzy",
    lucide_name: "rotate-cw",
    emoji: "😵",
  },
  IconEntry {
    name: "sleeping",
    lucide_name: "moon",
    emoji: "😴",
  },
  IconEntry {
    name: "wink",
    lucide_name: "smile",
    emoji: "😉",
  },
  IconEntry {
    name: "kiss",
    lucide_name: "heart",
    emoji: "😘",
  },
  IconEntry {
    name: "tongue",
    lucide_name: "smile",
    emoji: "😛",
  },
  IconEntry {
    name: "scream",
    lucide_name: "megaphone",
    emoji: "😱",
  },
  IconEntry {
    name: "fear",
    lucide_name: "triangle-alert",
    emoji: "😨",
  },
  IconEntry {
    name: "hug",
    lucide_name: "heart-handshake",
    emoji: "🤗",
  },
  IconEntry {
    name: "pray",
    lucide_name: "hand",
    emoji: "🙏",
  },
  IconEntry {
    name: "fist",
    lucide_name: "hand",
    emoji: "✊",
  },
  IconEntry {
    name: "muscle",
    lucide_name: "dumbbell",
    emoji: "💪",
  },
  IconEntry {
    name: "raised_hand",
    lucide_name: "hand",
    emoji: "✋",
  },
  IconEntry {
    name: "ok_hand",
    lucide_name: "circle-check",
    emoji: "👌",
  },
  IconEntry {
    name: "peace",
    lucide_name: "hand",
    emoji: "✌️",
  },
  IconEntry {
    name: "point_up",
    lucide_name: "arrow-up",
    emoji: "☝️",
  },
  IconEntry {
    name: "point_down",
    lucide_name: "arrow-down",
    emoji: "👇",
  },
  IconEntry {
    name: "point_left",
    lucide_name: "arrow-left",
    emoji: "👈",
  },
  IconEntry {
    name: "point_right",
    lucide_name: "arrow-right",
    emoji: "👉",
  },
  // Objects
  IconEntry {
    name: "ring",
    lucide_name: "circle",
    emoji: "💍",
  },
  IconEntry {
    name: "watch",
    lucide_name: "watch",
    emoji: "⌚",
  },
  IconEntry {
    name: "hat",
    lucide_name: "hard-hat",
    emoji: "🎩",
  },
  IconEntry {
    name: "shirt",
    lucide_name: "shirt",
    emoji: "👕",
  },
  IconEntry {
    name: "dress",
    lucide_name: "shirt",
    emoji: "👗",
  },
  IconEntry {
    name: "shoe",
    lucide_name: "footprints",
    emoji: "👟",
  },
  IconEntry {
    name: "bag",
    lucide_name: "shopping-bag",
    emoji: "👜",
  },
  IconEntry {
    name: "umbrella",
    lucide_name: "umbrella",
    emoji: "☂️",
  },
  IconEntry {
    name: "tent",
    lucide_name: "tent",
    emoji: "⛺",
  },
  IconEntry {
    name: "candle",
    lucide_name: "candle-stick-chart",
    emoji: "🕯️",
  },
  IconEntry {
    name: "lantern",
    lucide_name: "lamp",
    emoji: "🏮",
  },
  IconEntry {
    name: "mirror",
    lucide_name: "square",
    emoji: "🪞",
  },
  IconEntry {
    name: "soap",
    lucide_name: "droplets",
    emoji: "🧼",
  },
  IconEntry {
    name: "tooth",
    lucide_name: "square",
    emoji: "🦷",
  },
  IconEntry {
    name: "bone",
    lucide_name: "bone",
    emoji: "🦴",
  },
  // Sports
  IconEntry {
    name: "soccer",
    lucide_name: "circle-dot",
    emoji: "⚽",
  },
  IconEntry {
    name: "basketball",
    lucide_name: "circle-dot",
    emoji: "🏀",
  },
  IconEntry {
    name: "football",
    lucide_name: "circle-dot",
    emoji: "🏈",
  },
  IconEntry {
    name: "tennis",
    lucide_name: "circle-dot",
    emoji: "🎾",
  },
  IconEntry {
    name: "baseball",
    lucide_name: "circle-dot",
    emoji: "⚾",
  },
  IconEntry {
    name: "volleyball",
    lucide_name: "circle-dot",
    emoji: "🏐",
  },
  IconEntry {
    name: "golf",
    lucide_name: "flag",
    emoji: "⛳",
  },
  IconEntry {
    name: "bowling",
    lucide_name: "circle",
    emoji: "🎳",
  },
  IconEntry {
    name: "boxing",
    lucide_name: "dumbbell",
    emoji: "🥊",
  },
  IconEntry {
    name: "ski",
    lucide_name: "mountain-snow",
    emoji: "⛷️",
  },
  IconEntry {
    name: "snowboard",
    lucide_name: "mountain-snow",
    emoji: "🏂",
  },
  IconEntry {
    name: "surfing",
    lucide_name: "waves",
    emoji: "🏄",
  },
  IconEntry {
    name: "swimming",
    lucide_name: "waves",
    emoji: "🏊",
  },
  IconEntry {
    name: "cycling",
    lucide_name: "bike",
    emoji: "🚴",
  },
  IconEntry {
    name: "wrestling",
    lucide_name: "users",
    emoji: "🤼",
  },
  IconEntry {
    name: "medal",
    lucide_name: "medal",
    emoji: "🏅",
  },
  // Weather
  IconEntry {
    name: "rain",
    lucide_name: "cloud-rain",
    emoji: "🌧️",
  },
  IconEntry {
    name: "snow",
    lucide_name: "cloud-snow",
    emoji: "🌨️",
  },
  IconEntry {
    name: "fog",
    lucide_name: "cloud-fog",
    emoji: "🌫️",
  },
  IconEntry {
    name: "wind",
    lucide_name: "wind",
    emoji: "💨",
  },
  IconEntry {
    name: "thunder",
    lucide_name: "cloud-lightning",
    emoji: "⛈️",
  },
  IconEntry {
    name: "hurricane",
    lucide_name: "tornado",
    emoji: "🌀",
  },
  IconEntry {
    name: "temperature",
    lucide_name: "thermometer",
    emoji: "🌡️",
  },
  IconEntry {
    name: "thermometer",
    lucide_name: "thermometer",
    emoji: "🌡️",
  },
  // Symbols
  IconEntry {
    name: "recycle",
    lucide_name: "recycle",
    emoji: "♻️",
  },
  IconEntry {
    name: "peace_sign",
    lucide_name: "peace",
    emoji: "☮️",
  },
  IconEntry {
    name: "yin_yang",
    lucide_name: "circle-half",
    emoji: "☯️",
  },
  IconEntry {
    name: "cross",
    lucide_name: "cross",
    emoji: "✝️",
  },
  IconEntry {
    name: "crescent",
    lucide_name: "moon",
    emoji: "☪️",
  },
  IconEntry {
    name: "om",
    lucide_name: "infinity",
    emoji: "🕉️",
  },
  IconEntry {
    name: "wheelchair",
    lucide_name: "accessibility",
    emoji: "♿",
  },
  IconEntry {
    name: "biohazard",
    lucide_name: "biohazard",
    emoji: "☣️",
  },
  IconEntry {
    name: "radioactive",
    lucide_name: "radiation",
    emoji: "☢️",
  },
  IconEntry {
    name: "trident",
    lucide_name: "triangle",
    emoji: "🔱",
  },
  IconEntry {
    name: "anchor",
    lucide_name: "anchor",
    emoji: "⚓",
  },
  IconEntry {
    name: "fleur_de_lis",
    lucide_name: "flower-2",
    emoji: "⚜️",
  },
  // Music & instruments
  IconEntry {
    name: "guitar",
    lucide_name: "guitar",
    emoji: "🎸",
  },
  IconEntry {
    name: "drum",
    lucide_name: "drum",
    emoji: "🥁",
  },
  IconEntry {
    name: "trumpet",
    lucide_name: "music",
    emoji: "🎺",
  },
  IconEntry {
    name: "violin",
    lucide_name: "music",
    emoji: "🎻",
  },
  IconEntry {
    name: "piano",
    lucide_name: "piano",
    emoji: "🎹",
  },
  IconEntry {
    name: "saxophone",
    lucide_name: "music",
    emoji: "🎷",
  },
  // Vehicles
  IconEntry {
    name: "bus",
    lucide_name: "bus",
    emoji: "🚌",
  },
  IconEntry {
    name: "train",
    lucide_name: "train",
    emoji: "🚂",
  },
  IconEntry {
    name: "bicycle",
    lucide_name: "bike",
    emoji: "🚲",
  },
  IconEntry {
    name: "motorcycle",
    lucide_name: "bike",
    emoji: "🏍️",
  },
  IconEntry {
    name: "helicopter",
    lucide_name: "plane",
    emoji: "🚁",
  },
  IconEntry {
    name: "sailboat",
    lucide_name: "sailboat",
    emoji: "⛵",
  },
  IconEntry {
    name: "canoe",
    lucide_name: "sailboat",
    emoji: "🛶",
  },
  IconEntry {
    name: "ambulance",
    lucide_name: "ambulance",
    emoji: "🚑",
  },
  IconEntry {
    name: "fire_truck",
    lucide_name: "truck",
    emoji: "🚒",
  },
  IconEntry {
    name: "police_car",
    lucide_name: "car",
    emoji: "🚓",
  },
  IconEntry {
    name: "taxi",
    lucide_name: "car",
    emoji: "🚕",
  },
  // Buildings
  IconEntry {
    name: "hospital",
    lucide_name: "hospital",
    emoji: "🏥",
  },
  IconEntry {
    name: "church",
    lucide_name: "church",
    emoji: "⛪",
  },
  IconEntry {
    name: "mosque",
    lucide_name: "building",
    emoji: "🕌",
  },
  IconEntry {
    name: "temple",
    lucide_name: "building",
    emoji: "🛕",
  },
  IconEntry {
    name: "castle",
    lucide_name: "castle",
    emoji: "🏰",
  },
  IconEntry {
    name: "stadium",
    lucide_name: "building",
    emoji: "🏟️",
  },
  IconEntry {
    name: "factory",
    lucide_name: "factory",
    emoji: "🏭",
  },
  IconEntry {
    name: "office",
    lucide_name: "building-2",
    emoji: "🏢",
  },
  IconEntry {
    name: "bank",
    lucide_name: "landmark",
    emoji: "🏦",
  },
  // Unicode symbols and typography
  IconEntry {
    name: "emdash",
    lucide_name: "minus",
    emoji: "—",
  },
  IconEntry {
    name: "endash",
    lucide_name: "minus",
    emoji: "–",
  },
  IconEntry {
    name: "ellipsis",
    lucide_name: "more-horizontal",
    emoji: "…",
  },
  IconEntry {
    name: "bullet",
    lucide_name: "circle",
    emoji: "•",
  },
  IconEntry {
    name: "middot",
    lucide_name: "circle",
    emoji: "·",
  },
  IconEntry {
    name: "copyright",
    lucide_name: "circle",
    emoji: "©",
  },
  IconEntry {
    name: "registered",
    lucide_name: "circle",
    emoji: "®",
  },
  IconEntry {
    name: "trademark",
    lucide_name: "badge",
    emoji: "™",
  },
  IconEntry {
    name: "degree",
    lucide_name: "thermometer",
    emoji: "°",
  },
  IconEntry {
    name: "section",
    lucide_name: "hash",
    emoji: "§",
  },
  IconEntry {
    name: "pilcrow",
    lucide_name: "pilcrow",
    emoji: "¶",
  },
  IconEntry {
    name: "dagger",
    lucide_name: "cross",
    emoji: "†",
  },
  IconEntry {
    name: "double_dagger",
    lucide_name: "cross",
    emoji: "‡",
  },
  IconEntry {
    name: "checkmark",
    lucide_name: "check",
    emoji: "✓",
  },
  IconEntry {
    name: "ballot_x",
    lucide_name: "x",
    emoji: "✗",
  },
  IconEntry {
    name: "left_arrow",
    lucide_name: "arrow-left",
    emoji: "←",
  },
  IconEntry {
    name: "right_arrow",
    lucide_name: "arrow-right",
    emoji: "→",
  },
  IconEntry {
    name: "up_arrow",
    lucide_name: "arrow-up",
    emoji: "↑",
  },
  IconEntry {
    name: "down_arrow",
    lucide_name: "arrow-down",
    emoji: "↓",
  },
  IconEntry {
    name: "double_right_arrow",
    lucide_name: "arrow-right",
    emoji: "⇒",
  },
  IconEntry {
    name: "left_right_arrow",
    lucide_name: "arrow-left-right",
    emoji: "⇔",
  },
  IconEntry {
    name: "approx",
    lucide_name: "equal",
    emoji: "≈",
  },
  IconEntry {
    name: "not_equal",
    lucide_name: "equal-not",
    emoji: "≠",
  },
  IconEntry {
    name: "less_equal",
    lucide_name: "chevron-left",
    emoji: "≤",
  },
  IconEntry {
    name: "greater_equal",
    lucide_name: "chevron-right",
    emoji: "≥",
  },
  IconEntry {
    name: "empty_set",
    lucide_name: "circle",
    emoji: "∅",
  },
  IconEntry {
    name: "element_of",
    lucide_name: "log-in",
    emoji: "∈",
  },
  IconEntry {
    name: "subset",
    lucide_name: "chevron-left",
    emoji: "⊂",
  },
  IconEntry {
    name: "superset",
    lucide_name: "chevron-right",
    emoji: "⊃",
  },
  IconEntry {
    name: "union",
    lucide_name: "merge",
    emoji: "∪",
  },
  IconEntry {
    name: "intersection",
    lucide_name: "merge",
    emoji: "∩",
  },
  IconEntry {
    name: "forall",
    lucide_name: "a-large-small",
    emoji: "∀",
  },
  IconEntry {
    name: "exists",
    lucide_name: "search",
    emoji: "∃",
  },
  IconEntry {
    name: "therefore",
    lucide_name: "triangle",
    emoji: "∴",
  },
  IconEntry {
    name: "because",
    lucide_name: "triangle",
    emoji: "∵",
  },
  // Technology & gadgets
  IconEntry {
    name: "laptop",
    lucide_name: "laptop",
    emoji: "💻",
  },
  IconEntry {
    name: "desktop",
    lucide_name: "monitor",
    emoji: "🖥️",
  },
  IconEntry {
    name: "tablet",
    lucide_name: "tablet",
    emoji: "📱",
  },
  IconEntry {
    name: "smartphone",
    lucide_name: "smartphone",
    emoji: "📱",
  },
  IconEntry {
    name: "printer",
    lucide_name: "printer",
    emoji: "🖨️",
  },
  IconEntry {
    name: "mouse",
    lucide_name: "mouse",
    emoji: "🖱️",
  },
  IconEntry {
    name: "joystick",
    lucide_name: "joystick",
    emoji: "🕹️",
  },
  IconEntry {
    name: "battery",
    lucide_name: "battery",
    emoji: "🔋",
  },
  IconEntry {
    name: "plug",
    lucide_name: "plug",
    emoji: "🔌",
  },
  IconEntry {
    name: "satellite",
    lucide_name: "satellite",
    emoji: "🛰️",
  },
  IconEntry {
    name: "telescope",
    lucide_name: "telescope",
    emoji: "🔭",
  },
  IconEntry {
    name: "microscope",
    lucide_name: "microscope",
    emoji: "🔬",
  },
  // Activities
  IconEntry {
    name: "running",
    lucide_name: "person-standing",
    emoji: "🏃",
  },
  IconEntry {
    name: "dancing",
    lucide_name: "music",
    emoji: "💃",
  },
  IconEntry {
    name: "camping",
    lucide_name: "tent",
    emoji: "🏕️",
  },
  IconEntry {
    name: "fishing_pole",
    lucide_name: "fish",
    emoji: "🎣",
  },
  IconEntry {
    name: "climbing",
    lucide_name: "mountain",
    emoji: "🧗",
  },
  IconEntry {
    name: "yoga",
    lucide_name: "person-standing",
    emoji: "🧘",
  },
  IconEntry {
    name: "meditation",
    lucide_name: "person-standing",
    emoji: "🧘",
  },
  // Nature (additional)
  IconEntry {
    name: "volcano",
    lucide_name: "mountain",
    emoji: "🌋",
  },
  IconEntry {
    name: "desert",
    lucide_name: "sun",
    emoji: "🏜️",
  },
  IconEntry {
    name: "island",
    lucide_name: "palmtree",
    emoji: "🏝️",
  },
  IconEntry {
    name: "coral",
    lucide_name: "fish",
    emoji: "🪸",
  },
  IconEntry {
    name: "feather",
    lucide_name: "feather",
    emoji: "🪶",
  },
  IconEntry {
    name: "paw",
    lucide_name: "paw-print",
    emoji: "🐾",
  },
];

#[query_derived(TypedownDatabase)]
pub fn get_icon_module_typ<'db>(db: &'db TypedownDatabase) -> TdProductTyp<'db> {
  let icon_type = get_icon_typ(db).get();
  let mut fields = BTreeMap::new();
  for entry in ICON_ENTRIES {
    fields.insert(entry.name.to_string(), LazyTyp::eager(icon_type.into()));
  }
  TdProductTyp::new(db, None, fields)
}
