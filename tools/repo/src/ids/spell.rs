use super::{FAMILIES, Family, Id, Ids, TODAY_WORDS};

impl Ids {
    fn spell(&self, id: &Id, old: bool) -> Option<String> {
        let family_word = FAMILIES
            .iter()
            .find(|(_, f)| *f == id.family)
            .map(|(w, _)| *w);
        let head = match id.family {
            Family::Task if id.old == old => id.word.as_str(),
            Family::Task => TODAY_WORDS
                .iter()
                .find(|(w, l)| if old { *w == id.word } else { *l == id.word })
                .map(|(w, l)| if old { *l } else { *w })?,
            _ if old => self
                .aliases
                .iter()
                .find(|(_, w)| Some(w.as_str()) == family_word)?
                .0
                .as_str(),
            _ => family_word?,
        };
        Some(match (id.family, old) {
            (Family::Msg, _) => format!("{head}-{}-{}", id.day, id.n),
            (Family::Adr, true) => format!("{head}-{:04}", id.n),
            _ => format!("{head}-{}", id.n),
        })
    }

    pub fn old_form(&self, text: &str) -> String {
        let spelled = self.parse(text).and_then(|id| self.spell(&id, true));
        spelled.unwrap_or_else(|| text.to_owned())
    }

    pub fn spellings(&self, text: &str) -> Vec<String> {
        let mut found = vec![text.to_owned()];
        if let Some(id) = self.parse(text) {
            for form in [self.spell(&id, false), self.spell(&id, true)]
                .into_iter()
                .flatten()
            {
                if !found.contains(&form) {
                    found.push(form);
                }
            }
        }
        found
    }
}
