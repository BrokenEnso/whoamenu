pub struct Menu {
    items: Vec<String>,
    lowercase: Option<Vec<String>>,
    matches: Vec<usize>,
    query: String,
    pub selected: usize,
    first: usize,
    rows: usize,
}

impl Menu {
    pub fn new(items: Vec<String>, sensitive: bool, rows: usize) -> Self {
        let lowercase = (!sensitive).then(|| items.iter().map(|s| s.to_lowercase()).collect());
        Self {
            matches: (0..items.len()).collect(),
            items,
            lowercase,
            query: String::new(),
            selected: 0,
            first: 0,
            rows,
        }
    }

    pub fn filter(&mut self, query: String) {
        self.query = query;
        let needle = if self.lowercase.is_some() {
            self.query.to_lowercase()
        } else {
            self.query.clone()
        };
        let source = self.lowercase.as_ref().unwrap_or(&self.items);
        self.matches.clear();
        self.matches.extend(
            source
                .iter()
                .enumerate()
                .filter(|(_, s)| s.contains(&needle))
                .map(|(i, _)| i),
        );
        self.navigate(0);
    }

    pub fn navigate(&mut self, delta: isize) {
        self.selected = self
            .selected
            .saturating_add_signed(delta)
            .min(self.matches.len().saturating_sub(1));
        self.first = self
            .first
            .min(self.selected)
            .max((self.selected + 1).saturating_sub(self.rows));
        self.scroll(0);
    }

    pub fn scroll(&mut self, delta: isize) {
        self.first = self
            .first
            .saturating_add_signed(delta)
            .min(self.matches.len().saturating_sub(self.rows));
    }

    pub fn visible(&self) -> impl Iterator<Item = (usize, &str)> {
        self.matches
            .iter()
            .enumerate()
            .skip(self.first)
            .take(self.rows)
            .map(|(i, &idx)| (i, self.items[idx].as_str()))
    }

    pub fn accept(&self) -> Option<String> {
        let value = self
            .matches
            .get(self.selected)
            .map(|&i| self.items[i].as_str())
            .unwrap_or(self.query.trim());
        (!value.is_empty()).then(|| value.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filtering_preserves_original_unicode_and_clamps_selection() {
        let mut menu = Menu::new(vec!["A".into(), "B".into(), "👩🏽‍💻 Éditeur".into()], false, 2);
        menu.navigate(5);
        assert_eq!(menu.visible().next().unwrap().1, "B");
        menu.filter("édi".into());
        assert_eq!(menu.selected, 0);
        assert_eq!(menu.accept().as_deref(), Some("👩🏽‍💻 Éditeur"));
        menu.filter("  🚀  ".into());
        assert_eq!(menu.accept().as_deref(), Some("🚀"));
    }
    #[test]
    fn sensitive_search_and_free_input() {
        let mut menu = Menu::new(vec!["ABC".into()], true, 1);
        menu.filter("ab".into());
        assert_eq!(menu.accept().as_deref(), Some("ab"));
        let mut input = Menu::new(vec![], false, 1);
        assert_eq!(input.accept(), None);
        input.filter("🐈".into());
        assert_eq!(input.accept().as_deref(), Some("🐈"));
    }
}
