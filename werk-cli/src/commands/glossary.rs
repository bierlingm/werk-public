//! Glossary command handler.
//!
//! The instrument's vocabulary, learnable from inside the CLI. Each entry
//! pairs a foundation term with a working definition and the commands where
//! the term shows up. Definitions are compressed from
//! `designs/werk-conceptual-foundation.md` — that document remains the
//! authority; this surface exists so a new user (or agent) never has to
//! leave the terminal to decode a term.

use crate::error::WerkError;
use crate::output::Output;
use serde::Serialize;

/// A single glossary entry.
#[derive(Serialize)]
pub struct Entry {
    pub term: &'static str,
    pub group: &'static str,
    pub definition: &'static str,
    /// Commands where this concept is exercised.
    pub commands: &'static [&'static str],
    /// Alternate names accepted by lookup.
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    pub aliases: &'static [&'static str],
}

/// Display order for groups.
const GROUPS: &[&str] = &[
    "Structure",
    "Action",
    "Time",
    "Signals",
    "History",
    "Addressing",
];

const ENTRIES: &[Entry] = &[
    // ── Structure ──────────────────────────────────────────────────
    Entry {
        term: "tension",
        group: "Structure",
        definition: "A desire-reality pair held in structural relationship. The gap between \
                     what you want and what's true generates the energy for creative action.",
        commands: &["add", "show", "list", "tree"],
        aliases: &[],
    },
    Entry {
        term: "desire",
        group: "Structure",
        definition: "The articulated aim (always shown above reality). It evolves through \
                     contact with action — sharpening, expanding, or dissolving.",
        commands: &["desire", "add"],
        aliases: &["desired", "desired outcome"],
    },
    Entry {
        term: "reality",
        group: "Structure",
        definition: "The current ground truth (always shown below desire). Updating it \
                     honestly is the most important gesture — every downstream computation \
                     rests on this compression.",
        commands: &["reality", "add"],
        aliases: &["actual", "current reality"],
    },
    Entry {
        term: "theory of closure",
        group: "Structure",
        definition: "A tension's children: the composed action steps bridging from current \
                     reality to desired outcome. Hypotheses about how to cross the gap — \
                     they may be wrong and may need replacement.",
        commands: &["add -p", "tree", "position"],
        aliases: &["children", "action steps"],
    },
    Entry {
        term: "root tension",
        group: "Structure",
        definition: "A top-level tension organizing directed energy. Few roots held honestly \
                     produce more structural integrity than many held loosely.",
        commands: &["tree", "list --root"],
        aliases: &["root"],
    },
    Entry {
        term: "frontier",
        group: "Structure",
        definition: "Where accomplished reality meets remaining theory — the boundary where \
                     directed action meets now. What's actionable at this moment.",
        commands: &["show"],
        aliases: &["frontier of action"],
    },
    // ── Action ─────────────────────────────────────────────────────
    Entry {
        term: "gesture",
        group: "Action",
        definition: "The unit of meaningful change. Every CLI command is one gesture; \
                     gestures (not individual mutations) are the unit of undo and history.",
        commands: &["undo", "log"],
        aliases: &[],
    },
    Entry {
        term: "positioned",
        group: "Action",
        definition: "Committed to a place in the order of operations (1-based; position 1 \
                     is next). Vertical order in the tree reflects sequence, not calendar.",
        commands: &["position", "list --positioned"],
        aliases: &["position", "order of operations"],
    },
    Entry {
        term: "held",
        group: "Action",
        definition: "Acknowledged but not yet sequenced — no position. A candidate move \
                     awaiting commitment to the theory of closure.",
        commands: &["hold", "list --held"],
        aliases: &["hold", "unpositioned"],
    },
    Entry {
        term: "resolve",
        group: "Action",
        definition: "Mark a step accomplished. It crosses the frontier and becomes reality. \
                     Resolution transforms, it does not delete.",
        commands: &["resolve", "reopen"],
        aliases: &["resolved", "resolution"],
    },
    Entry {
        term: "release",
        group: "Action",
        definition: "Let go of a tension without accomplishment. Requires a reason. A \
                     structural move as significant as resolution.",
        commands: &["release", "reopen"],
        aliases: &["released"],
    },
    Entry {
        term: "compose",
        group: "Action",
        definition: "Create a parent for one or more existing tensions (creating up). The \
                     inverse of decomposing — reveals implicit coherence.",
        commands: &["compose"],
        aliases: &["compose up"],
    },
    Entry {
        term: "split",
        group: "Action",
        definition: "Divide a tension that contains distinct concerns into two or more \
                     tensions. Provenance is kept: the new tensions carry split_from edges \
                     back to the original.",
        commands: &["split"],
        aliases: &[],
    },
    Entry {
        term: "merge",
        group: "Action",
        definition: "Combine tensions that are the same concern seen from different angles. \
                     Different from compose (which creates a parent); merge recognizes \
                     identity. Provenance kept via merged_into edges.",
        commands: &["merge"],
        aliases: &[],
    },
    Entry {
        term: "note",
        group: "Action",
        definition: "A first-class observation attached to a tension or the workspace: to \
                     notice, to record, and a unit of performance all at once.",
        commands: &["note"],
        aliases: &["notes"],
    },
    // ── Time ───────────────────────────────────────────────────────
    Entry {
        term: "horizon",
        group: "Time",
        definition: "A deadline with variable precision: \"2026\", \"2026-05\", or \
                     \"2026-05-15\". \"2026-05\" means by end of May — the precision \
                     implies a window.",
        commands: &["horizon", "add --horizon"],
        aliases: &["deadline"],
    },
    Entry {
        term: "urgency",
        group: "Time",
        definition: "Elapsed fraction of the deadline window. 0.0 = just entered the \
                     window, 1.0 = at deadline, above 1.0 = overdue. Computed only when \
                     you set a horizon — no deadline, no urgency.",
        commands: &["list", "show", "stats"],
        aliases: &[],
    },
    Entry {
        term: "snooze",
        group: "Time",
        definition: "Hide a tension until a future date without releasing it. It stays \
                     active but leaves the frontier and survey until the date arrives.",
        commands: &["snooze", "list --all"],
        aliases: &["snoozed"],
    },
    Entry {
        term: "recurrence",
        group: "Time",
        definition: "A tension that re-activates on an interval after resolution. For \
                     recurring practices, reviews, and maintenance rhythms.",
        commands: &["recur"],
        aliases: &["recur", "recurring"],
    },
    // ── Signals ────────────────────────────────────────────────────
    Entry {
        term: "signal",
        group: "Signals",
        definition: "A fact surfaced by exception because it is action-relevant. Legend: \
                     ! overdue, ‡ critical path, ↥ containment, ⇅ sequencing, ↝ drift. \
                     Silence is the default state.",
        commands: &["list --signals", "stats --temporal"],
        aliases: &["signals"],
    },
    Entry {
        term: "containment violation",
        group: "Signals",
        definition: "A child's deadline exceeds its parent's. The instrument offers \
                     pathways: keep as-is, clip child to parent, extend parent, promote \
                     child to sibling, or remove the child deadline.",
        commands: &["horizon", "move", "add"],
        aliases: &["containment"],
    },
    Entry {
        term: "sequencing pressure",
        group: "Signals",
        definition: "A step ordered later has an earlier deadline than a preceding step. \
                     The order says wait; the deadline says now. Noteworthy, not \
                     necessarily wrong.",
        commands: &["position", "stats --temporal"],
        aliases: &["sequencing"],
    },
    Entry {
        term: "critical path",
        group: "Signals",
        definition: "A child whose deadline crowds the parent's deadline — the bottleneck \
                     in the theory of closure. Recursive through the tree.",
        commands: &["stats --temporal"],
        aliases: &[],
    },
    // ── History ────────────────────────────────────────────────────
    Entry {
        term: "epoch",
        group: "History",
        definition: "A snapshot of a tension's delta (desire, reality, children) at a phase \
                     transition. Reality and desire updates create epoch boundaries by \
                     default (--no-epoch to skip).",
        commands: &["epoch", "log"],
        aliases: &["epochs", "phase transition"],
    },
    Entry {
        term: "logbase",
        group: "History",
        definition: "The queryable substrate of all prior epochs across all tensions, \
                     linked by provenance (splits and merges), time, and content. Not dead \
                     history — compacted meaning.",
        commands: &["log"],
        aliases: &["logbook"],
    },
    Entry {
        term: "provenance",
        group: "History",
        definition: "Where a tension came from structurally — split/merge lineage, distinct \
                     from parent-child containment. Recorded as typed edges.",
        commands: &["log", "split", "merge"],
        aliases: &["edges", "lineage"],
    },
    // ── Addressing ─────────────────────────────────────────────────
    Entry {
        term: "short code",
        group: "Addressing",
        definition: "The user-facing identifier for a tension: #42. Auto-assigned, stable, \
                     and accepted everywhere a tension reference is — use it instead of \
                     ULIDs.",
        commands: &["show", "resolve"],
        aliases: &["#42", "id"],
    },
    Entry {
        term: "deep address",
        group: "Addressing",
        definition: "Addresses below the tension level: #42~e3 (epoch 3), #42.n3 (note 3), \
                     #42@2026-03 (as of March 2026), g:ULID (gesture). Understood by werk \
                     log and the command palette.",
        commands: &["log"],
        aliases: &["address", "addressing"],
    },
];

/// Case-insensitive lookup by term or alias, falling back to substring match.
fn find(query: &str) -> Option<&'static Entry> {
    let q = query.trim().trim_start_matches('#').to_lowercase();
    let q = q.as_str();
    ENTRIES
        .iter()
        .find(|e| e.term == q || e.aliases.iter().any(|a| a.to_lowercase() == q))
        .or_else(|| ENTRIES.iter().find(|e| e.term.contains(q)))
}

fn wrap(text: &str, width: usize, indent: usize) -> String {
    let pad = " ".repeat(indent);
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && line.len() + 1 + word.len() > width {
            lines.push(line.clone());
            line.clear();
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines.join(&format!("\n{}", pad))
}

fn print_entry(entry: &Entry) {
    println!("  {}", entry.term);
    println!("      {}", wrap(entry.definition, 68, 6));
    println!("      → {}", entry.commands.join(", "));
}

pub fn cmd_glossary(output: &Output, term: Option<String>) -> Result<(), WerkError> {
    if let Some(query) = term {
        let Some(entry) = find(&query) else {
            let known = ENTRIES
                .iter()
                .map(|e| e.term)
                .collect::<Vec<_>>()
                .join(", ");
            return Err(WerkError::InvalidInput(format!(
                "no glossary entry for '{}'. Known terms: {}",
                query, known
            )));
        };
        if output.is_structured() {
            output.print_structured(entry).map_err(WerkError::IoError)?;
        } else {
            println!();
            print_entry(entry);
            println!();
        }
        return Ok(());
    }

    if output.is_structured() {
        #[derive(Serialize)]
        struct Glossary {
            terms: &'static [Entry],
        }
        output
            .print_structured(&Glossary { terms: ENTRIES })
            .map_err(WerkError::IoError)?;
        return Ok(());
    }

    println!();
    println!("werk glossary — the instrument's vocabulary");
    println!("(full treatment: designs/werk-conceptual-foundation.md)");
    for group in GROUPS {
        println!();
        println!("{}", group);
        for entry in ENTRIES.iter().filter(|e| e.group == *group) {
            print_entry(entry);
        }
    }
    println!();
    println!("Look up one term: werk glossary <term>   Structured: werk glossary --json");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_entry_has_known_group() {
        for e in ENTRIES {
            assert!(GROUPS.contains(&e.group), "unknown group for {}", e.term);
        }
    }

    #[test]
    fn lookup_finds_term_alias_and_substring() {
        assert_eq!(find("tension").unwrap().term, "tension");
        assert_eq!(find("deadline").unwrap().term, "horizon");
        assert_eq!(find("LOGBOOK").unwrap().term, "logbase");
        assert_eq!(find("clos").unwrap().term, "theory of closure");
        assert!(find("flibbertigibbet").is_none());
    }

    #[test]
    fn terms_are_unique() {
        let mut seen = std::collections::HashSet::new();
        for e in ENTRIES {
            assert!(seen.insert(e.term), "duplicate term {}", e.term);
        }
    }
}
