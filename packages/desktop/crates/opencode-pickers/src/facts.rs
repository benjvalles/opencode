//! One model's facts, shared by the dialog flyout's details (`flyout::details`) and the presets
//! menu's hover help: what its provider and context are, what it reads and writes, whether it
//! reasons, and whether it calls tools (`details.tsx:13-43,150-172`).

use rune::{El, HelpKey};
use rune_theme_opencode::icons as ic;

use crate::{Model, Pickers};

/// What the flyout and the hover help say about a model.
pub(crate) struct Facts {
    /// `Provider · 200K context`.
    pub(crate) summary: String,
    /// What it reads, already localized.
    pub(crate) inputs: Vec<&'static str>,
    /// What it produces, already localized.
    pub(crate) outputs: Vec<&'static str>,
    pub(crate) reasoning: bool,
    pub(crate) tools: bool,
}

impl Facts {
    /// The flyout's one-line abilities (`details.tsx:38-43`): what it reads, then tools.
    pub(crate) fn abilities(&self) -> Vec<&'static str> {
        self.inputs
            .iter()
            .copied()
            .chain(self.tools.then(|| opencode_i18n::t!("model.details.tools")))
            .collect()
    }
}

pub(crate) fn facts(pk: &Pickers, model: &Model) -> Facts {
    let context = pk.catalog.limits.get(&model.key).copied().unwrap_or(0);
    Facts {
        summary: opencode_i18n::t!("model.details.summary", provider = model.group.as_str(), context = compact(context)),
        inputs: model.inputs.iter().map(input_label).collect(),
        outputs: model.outputs.iter().map(input_label).collect(),
        reasoning: model.reasoning(),
        tools: model.tools(),
    }
}

/// The facts as a multi-row hover help: the old model tooltip's provider, inputs, reasoning and
/// context (`tooltip.tsx:125-134`), plus outputs and tools from its details panel. Each ability
/// carries its icon as a help keycap (`details.tsx:75-127`); native macOS tooltips read their
/// labels instead.
pub(crate) fn help(el: El, pk: &Pickers, model: &Model) -> El {
    let facts = facts(pk, model);
    // Desktop's tooltip opened at once (`openDelay={0}`); Rune's help waits by default.
    let mut el = el.help(facts.summary).help_delay(0.0);
    if !facts.inputs.is_empty() {
        el = el
            .help_row(opencode_i18n::t!("model.details.input"))
            .help_keys(model.inputs.iter().map(modality_key));
    }
    if !facts.outputs.is_empty() {
        el = el
            .help_row(opencode_i18n::t!("model.details.output"))
            .help_keys(model.outputs.iter().map(modality_key));
    }
    el = el
        .help_row(format!(
            "{}: {}",
            opencode_i18n::t!("model.tooltip.reasoning"),
            if facts.reasoning {
                opencode_i18n::t!("model.tooltip.reasoning.allowed")
            } else {
                opencode_i18n::t!("model.tooltip.reasoning.none")
            }
        ))
        .help_keys([HelpKey::icon(&ic::OUTLINE_BRAIN, opencode_i18n::t!("model.tooltip.reasoning"))]);
    if facts.tools {
        el = el
            .help_row(opencode_i18n::t!("model.details.tools"))
            .help_keys([HelpKey::icon(&ic::TERMINAL, opencode_i18n::t!("model.details.tools"))]);
    }
    el
}

/// A modality's icon in the help tooltip, labelled for the element tree, native tooltips, and
/// assistive technology.
fn modality_key(input: &str) -> HelpKey {
    let icon = match input {
        "text" => &ic::OUTLINE_TEXT,
        "image" => &ic::OUTLINE_PHOTO,
        "pdf" => &ic::FILE_DOCUMENT,
        "audio" => &ic::OUTLINE_AUDIO,
        _ => &ic::OUTLINE_VIDEO,
    };
    HelpKey::icon(icon, input_label(input))
}

fn input_label(input: &str) -> &'static str {
    match input {
        "text" => opencode_i18n::t!("model.details.input.text"),
        "image" => opencode_i18n::t!("model.details.input.image"),
        "pdf" => opencode_i18n::t!("model.details.input.pdf"),
        "audio" => opencode_i18n::t!("model.details.input.audio"),
        _ => opencode_i18n::t!("model.details.input.video"),
    }
}

/// A token count as `Intl.NumberFormat`'s compact notation with no fractions, truncated:
/// 200K, 1M.
fn compact(n: u64) -> String {
    [(1_000_000_000_000, "T"), (1_000_000_000, "B"), (1_000_000, "M"), (1_000, "K")]
        .into_iter()
        .find(|(at, _)| n >= *at)
        .map_or_else(|| n.to_string(), |(at, unit)| format!("{}{unit}", n / at))
}
