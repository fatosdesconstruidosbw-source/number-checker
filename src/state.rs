//! Lógica da conferência: quais números estão marcados, contagem e relatório.

use std::collections::BTreeSet;

pub const DEFAULT_TOTAL: u32 = 200;
pub const MIN_TOTAL: u32 = 1;
pub const MAX_TOTAL: u32 = 9999;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checker {
    total: u32,
    /// Números marcados. Pode conter números acima de `total` (quando a
    /// quantidade é reduzida) — eles são ignorados nas contagens e voltam
    /// a valer se a quantidade for aumentada de novo.
    marked: BTreeSet<u32>,
    /// `false` = ainda na tela de escolher a quantidade.
    started: bool,
}

impl Default for Checker {
    fn default() -> Self {
        Self::new(DEFAULT_TOTAL)
    }
}

impl Checker {
    pub fn new(total: u32) -> Self {
        Self {
            total: total.clamp(MIN_TOTAL, MAX_TOTAL),
            marked: BTreeSet::new(),
            started: false,
        }
    }

    pub fn total(&self) -> u32 {
        self.total
    }

    pub fn set_total(&mut self, total: u32) {
        self.total = total.clamp(MIN_TOTAL, MAX_TOTAL);
    }

    pub fn started(&self) -> bool {
        self.started
    }

    /// Começa a conferência com a quantidade atual.
    pub fn start(&mut self) {
        self.started = true;
    }

    pub fn is_marked(&self, n: u32) -> bool {
        self.marked.contains(&n)
    }

    /// Marca ou desmarca um número. Retorna `true` se ficou marcado.
    pub fn toggle(&mut self, n: u32) -> bool {
        if n < 1 || n > self.total {
            return false;
        }
        if self.marked.remove(&n) {
            false
        } else {
            self.marked.insert(n);
            true
        }
    }

    pub fn marked_count(&self) -> u32 {
        self.marked.range(1..=self.total).count() as u32
    }

    pub fn missing_count(&self) -> u32 {
        self.total - self.marked_count()
    }

    pub fn missing(&self) -> Vec<u32> {
        (1..=self.total)
            .filter(|n| !self.marked.contains(n))
            .collect()
    }

    pub fn has_any_mark(&self) -> bool {
        self.marked_count() > 0
    }

    /// Apaga as marcações e volta para a tela de escolher a quantidade.
    pub fn reset(&mut self) {
        self.marked.clear();
        self.started = false;
    }

    pub fn report_text(&self) -> String {
        let missing = self.missing();
        let mut s = String::new();
        s.push_str("Number Checker - Relatório\n");
        s.push_str(&format!("Total de números: {}\n", self.total));
        s.push_str(&format!("Marcados: {}\n", self.marked_count()));
        s.push_str(&format!("Faltantes: {}\n\n", missing.len()));
        if missing.is_empty() {
            s.push_str(&format!(
                "Nenhum número faltante. Todos os {} números foram marcados.",
                self.total
            ));
        } else {
            s.push_str("Números faltantes:\n");
            let list: Vec<String> = missing.iter().map(|n| n.to_string()).collect();
            s.push_str(&list.join(", "));
        }
        s
    }

    /// Formato de arquivo simples:
    /// ```text
    /// total=200
    /// marked=1,5,17
    /// ```
    pub fn serialize(&self) -> String {
        let list: Vec<String> = self.marked.iter().map(|n| n.to_string()).collect();
        format!(
            "total={}\nstarted={}\nmarked={}\n",
            self.total,
            u8::from(self.started),
            list.join(",")
        )
    }

    pub fn deserialize(text: &str) -> Self {
        let mut checker = Checker::default();
        for line in text.lines() {
            let line = line.trim();
            if let Some(v) = line.strip_prefix("total=") {
                if let Ok(t) = v.trim().parse::<u32>() {
                    checker.set_total(t);
                }
            } else if let Some(v) = line.strip_prefix("started=") {
                checker.started = v.trim() == "1";
            } else if let Some(v) = line.strip_prefix("marked=") {
                checker.marked = v
                    .split(',')
                    .filter_map(|x| x.trim().parse::<u32>().ok())
                    .filter(|&n| (1..=MAX_TOTAL).contains(&n))
                    .collect();
            }
        }
        checker
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_200() {
        let c = Checker::default();
        assert_eq!(c.total(), 200);
        assert_eq!(c.marked_count(), 0);
        assert_eq!(c.missing_count(), 200);
    }

    #[test]
    fn toggle_marks_and_unmarks() {
        let mut c = Checker::default();
        assert!(c.toggle(5));
        assert!(c.is_marked(5));
        assert_eq!(c.marked_count(), 1);
        assert!(!c.toggle(5));
        assert!(!c.is_marked(5));
        assert_eq!(c.marked_count(), 0);
    }

    #[test]
    fn toggle_out_of_range_is_ignored() {
        let mut c = Checker::new(10);
        assert!(!c.toggle(0));
        assert!(!c.toggle(11));
        assert_eq!(c.marked_count(), 0);
    }

    #[test]
    fn missing_in_order() {
        let mut c = Checker::new(6);
        for n in [6, 1, 3] {
            c.toggle(n);
        }
        assert_eq!(c.missing(), vec![2, 4, 5]);
        assert_eq!(c.missing_count(), 3);
    }

    #[test]
    fn shrinking_keeps_marks_for_later() {
        let mut c = Checker::new(10);
        c.toggle(9);
        c.toggle(2);
        c.set_total(5);
        assert_eq!(c.marked_count(), 1);
        assert_eq!(c.missing(), vec![1, 3, 4, 5]);
        c.set_total(10);
        assert_eq!(c.marked_count(), 2);
    }

    #[test]
    fn total_is_clamped() {
        let mut c = Checker::new(0);
        assert_eq!(c.total(), MIN_TOTAL);
        c.set_total(100_000);
        assert_eq!(c.total(), MAX_TOTAL);
    }

    #[test]
    fn reset_clears() {
        let mut c = Checker::default();
        c.toggle(1);
        c.toggle(200);
        c.start();
        c.reset();
        assert_eq!(c.marked_count(), 0);
        assert!(!c.has_any_mark());
        assert!(!c.started());
        assert_eq!(c.total(), 200);
    }

    #[test]
    fn roundtrip() {
        let mut c = Checker::new(300);
        c.toggle(1);
        c.toggle(250);
        c.start();
        let back = Checker::deserialize(&c.serialize());
        assert_eq!(back, c);
    }

    #[test]
    fn starts_on_setup_screen() {
        let c = Checker::default();
        assert!(!c.started());
        // arquivo da versão anterior (sem "started") abre na tela inicial
        assert!(!Checker::deserialize("total=50\nmarked=1,2").started());
    }

    #[test]
    fn deserialize_garbage_falls_back() {
        let c = Checker::deserialize("lixo\ntotal=abc\nmarked=x,,3");
        assert_eq!(c.total(), 200);
        assert!(c.is_marked(3));
        assert_eq!(c.marked_count(), 1);
    }

    #[test]
    fn report_lists_missing() {
        let mut c = Checker::new(5);
        c.toggle(2);
        c.toggle(4);
        let r = c.report_text();
        assert!(r.contains("Total de números: 5"));
        assert!(r.contains("Marcados: 2"));
        assert!(r.contains("Faltantes: 3"));
        assert!(r.ends_with("Números faltantes:\n1, 3, 5"));
    }

    #[test]
    fn report_when_complete() {
        let mut c = Checker::new(2);
        c.toggle(1);
        c.toggle(2);
        assert!(c.report_text().contains("Nenhum número faltante"));
    }
}
