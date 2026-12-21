use std::collections::BTreeSet;

use mitos_plugin::{
    Plugin,
    motion::{CharMotion, Edge, Jump, Key, Label, LineMotion, Outcome, Preview, Viewport},
};

const MOTIONS: &[(&str, &str, CharMotion)] = &[
    (
        "forward",
        "Extend forward to a labelled character match.",
        CharMotion::Forward,
    ),
    (
        "backward",
        "Extend backward to a labelled character match.",
        CharMotion::Backward,
    ),
    (
        "forward-till",
        "Extend forward to just before a labelled character match.",
        CharMotion::ForwardTill,
    ),
    (
        "backward-till",
        "Extend backward to just after a labelled character match.",
        CharMotion::BackwardTill,
    ),
];

fn setup(editor: &mut Plugin) {
    for &(name, description, kind) in MOTIONS {
        editor
            .motion(name, description, move |view, query, key| {
                Ok(step(kind, view, query, key))
            })
            .multi_selection(kind);
    }
}

mitos_plugin::export!(setup);

fn step(kind: CharMotion, view: &Viewport, mut query: String, input: Key) -> Outcome {
    let (forward, till) = match kind {
        CharMotion::Forward => (true, false),
        CharMotion::ForwardTill => (true, true),
        CharMotion::Backward => (false, false),
        CharMotion::BackwardTill => (false, true),
    };
    let text = view.text.chars().collect::<Vec<_>>();
    let cursor = (view.cursor - view.offset) as usize;
    match input {
        Key::Enter => {
            return Outcome::Line(match (forward, till) {
                (true, false) => LineMotion::EndWithNewline,
                (true, true) => LineMotion::End,
                (false, false) => LineMotion::Start,
                (false, true) => LineMotion::FirstNonblank,
            });
        }
        Key::Backspace => {
            query.pop();
        }
        Key::Character(character) => {
            if let Some((start, _)) = labelled(&text, cursor, forward, &query, &view.alphabet)
                .into_iter()
                .find(|&(_, label)| label == character)
            {
                let last = start + query.chars().count() - 1;
                let (position, edge) = match (forward, till) {
                    (true, true) => (start, Edge::Before),
                    (true, false) => (last, Edge::At),
                    (false, true) => (last, Edge::After),
                    (false, false) => (start, Edge::At),
                };
                return Outcome::Jump(Jump {
                    position: view.offset + position as u32,
                    edge,
                });
            }
            query.push(character);
        }
    }
    if query.is_empty() || query.len() > 64 {
        return Outcome::Cancel;
    }
    let last = query.chars().count() - 1;
    let labels = labelled(&text, cursor, forward, &query, &view.alphabet)
        .into_iter()
        .map(|(start, character)| Label {
            position: view.offset + (start + last) as u32,
            character,
        })
        .collect::<Vec<_>>();
    if labels.is_empty() {
        return Outcome::Cancel;
    }
    Outcome::Preview(Preview { query, labels })
}

/// A label never shadows the next character of any candidate, so typing that
/// character can refine the search even when the candidate itself has no label.
fn labelled(
    text: &[char],
    cursor: usize,
    forward: bool,
    query: &str,
    alphabet: &[char],
) -> Vec<(usize, char)> {
    let query = query.chars().collect::<Vec<_>>();
    if query.is_empty() {
        return Vec::new();
    }
    let mut starts = Vec::new();
    let mut trailing = BTreeSet::new();
    for (index, window) in text.windows(query.len()).enumerate() {
        let in_direction = if forward {
            index > cursor
        } else {
            index + query.len() <= cursor
        };
        if in_direction && window == query {
            starts.push(index);
            if let Some(&next) = text.get(index + query.len()) {
                trailing.insert(next);
            }
        }
    }
    if !forward {
        starts.reverse();
    }
    starts
        .into_iter()
        .zip(alphabet.iter().copied().filter(|ch| trailing.insert(*ch)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refine_a_search_then_backspace_and_take_a_label() {
        let view = Viewport {
            offset: 10,
            text: "x 界a 界b".into(),
            cursor: 10,
            alphabet: vec!['a', 's', 'd'],
        };
        let next = |query, key| step(CharMotion::Forward, &view, query, key);
        let Outcome::Preview(first) = next(String::new(), Key::Character('界')) else {
            panic!("expected labels");
        };
        assert_eq!(
            first
                .labels
                .iter()
                .map(|l| (l.position, l.character))
                .collect::<Vec<_>>(),
            [(12, 's'), (15, 'd')]
        );
        let Outcome::Preview(refined) = next(first.query, Key::Character('a')) else {
            panic!("expected a narrower search");
        };
        assert_eq!(refined.query, "界a");
        assert_eq!(refined.labels.len(), 1);
        let Outcome::Preview(restored) = next(refined.query, Key::Backspace) else {
            panic!("expected the original search");
        };
        assert_eq!(restored.labels.len(), 2);
        let Outcome::Jump(jump) = next(restored.query, Key::Character('d')) else {
            panic!("expected a jump");
        };
        assert_eq!(jump.position, 15);
        assert!(matches!(next("界".into(), Key::Backspace), Outcome::Cancel));
    }

    #[test]
    fn jumps_use_document_offsets_and_keep_the_requested_edge() {
        let view = Viewport {
            offset: 10,
            text: "界ab x 界ab".into(),
            cursor: 14,
            alphabet: vec!['s'],
        };
        use CharMotion::*;
        for (kind, position, edge) in [
            (Forward, 17, Edge::At),
            (ForwardTill, 16, Edge::Before),
            (Backward, 10, Edge::At),
            (BackwardTill, 11, Edge::After),
        ] {
            let Outcome::Jump(jump) = step(kind, &view, "界a".into(), Key::Character('s')) else {
                panic!("expected a jump");
            };
            assert_eq!(jump.position, position);
            assert_eq!(jump.edge, edge);
        }
    }

    #[test]
    fn labels_follow_direction_and_do_not_steal_refinement_keys() {
        let text = "z界q 界a 界界".chars().collect::<Vec<_>>();
        let alphabet = ['a', 's', 'q', 'd', 'e'];
        assert_eq!(
            labelled(&text, 0, true, "界", &alphabet),
            [(1, 's'), (4, 'd'), (7, 'e')]
        );
        assert_eq!(
            labelled(&text, 8, false, "界", &alphabet),
            [(7, 's'), (4, 'd'), (1, 'e')]
        );
        assert_eq!(labelled(&text, 0, true, "界q", &alphabet), [(1, 'a')]);
    }
}
