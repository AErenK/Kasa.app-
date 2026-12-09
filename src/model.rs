use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Currency {
    Try,
    Usd,
    Eur,
    Gbp,
}

impl Currency {
    pub fn symbol(&self) -> &'static str {
        match self {
            Currency::Try => "TL",
            Currency::Usd => "$",
            Currency::Eur => "€",
            Currency::Gbp => "£",
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            Currency::Try => "TRY",
            Currency::Usd => "USD",
            Currency::Eur => "EUR",
            Currency::Gbp => "GBP",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s.trim().to_uppercase().as_str() {
            "USD" => Currency::Usd,
            "EUR" => Currency::Eur,
            "GBP" => Currency::Gbp,
            _ => Currency::Try,
        }
    }

    pub fn format(&self, amount: f64) -> String {
        match self {
            Currency::Try => format!("{amount:.2} TL"),
            Currency::Usd => format!("${amount:.2}"),
            Currency::Eur => format!("€{amount:.2}"),
            Currency::Gbp => format!("£{amount:.2}"),
        }
    }

    pub fn format_short(&self, amount: f64) -> String {
        match self {
            Currency::Try => format!("{amount:.0} TL"),
            Currency::Usd => format!("${amount:.0}"),
            Currency::Eur => format!("€{amount:.0}"),
            Currency::Gbp => format!("£{amount:.0}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccentChoice {
    Blue,
    Emerald,
    Violet,
    Amber,
}

impl AccentChoice {
    pub fn label(&self) -> &'static str {
        match self {
            AccentChoice::Blue => "Okyanus Mavisi",
            AccentChoice::Emerald => "Zümrüt Yeşili",
            AccentChoice::Violet => "Kraliyet Moru",
            AccentChoice::Amber => "Kehribar Turuncu",
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            AccentChoice::Blue => "blue",
            AccentChoice::Emerald => "emerald",
            AccentChoice::Violet => "violet",
            AccentChoice::Amber => "amber",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "emerald" => AccentChoice::Emerald,
            "violet" => AccentChoice::Violet,
            "amber" => AccentChoice::Amber,
            _ => AccentChoice::Blue,
        }
    }

    pub fn rgb(&self, dark_mode: bool) -> [u8; 3] {
        match (self, dark_mode) {
            (AccentChoice::Blue, true) => [59, 130, 246],
            (AccentChoice::Blue, false) => [37, 99, 235],
            (AccentChoice::Emerald, true) => [16, 185, 129],
            (AccentChoice::Emerald, false) => [5, 150, 105],
            (AccentChoice::Violet, true) => [139, 92, 246],
            (AccentChoice::Violet, false) => [124, 58, 237],
            (AccentChoice::Amber, true) => [245, 158, 11],
            (AccentChoice::Amber, false) => [217, 119, 6],
        }
    }
}

#[derive(Debug, Clone)]
pub struct AppSettings {
    pub dark_mode: bool,
    pub accent: AccentChoice,
    pub currency: Currency,
    pub savings_target_pct: f64,
    pub ui_scale: f32,
    pub auto_apply_recurring: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            dark_mode: true,
            accent: AccentChoice::Blue,
            currency: Currency::Try,
            savings_target_pct: 20.0,
            ui_scale: 1.0,
            auto_apply_recurring: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TxKind {
    Income,
    Expense,
}

impl TxKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            TxKind::Income => "gelir",
            TxKind::Expense => "gider",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            TxKind::Income => "Gelir",
            TxKind::Expense => "Gider",
        }
    }

    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_lowercase().as_str() {
            "gelir" | "income" | "+" => Ok(TxKind::Income),
            "gider" | "expense" | "-" => Ok(TxKind::Expense),
            other => Err(format!("Bilinmeyen işlem türü: '{other}'")),
        }
    }
}

impl fmt::Display for TxKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Category {
    Food,
    Transport,
    Bills,
    Health,
    Entertainment,
    Shopping,
    Salary,
    Other(String),
}

impl Category {
    pub fn presets() -> &'static [Category] {
        &[
            Category::Food,
            Category::Transport,
            Category::Bills,
            Category::Health,
            Category::Entertainment,
            Category::Shopping,
            Category::Salary,
        ]
    }

    pub fn color_rgb(&self) -> [u8; 3] {
        match self {
            Category::Food => [245, 158, 11],
            Category::Transport => [59, 130, 246],
            Category::Bills => [239, 68, 68],
            Category::Health => [16, 185, 129],
            Category::Entertainment => [168, 85, 247],
            Category::Shopping => [236, 72, 153],
            Category::Salary => [34, 197, 94],
            Category::Other(_) => [148, 163, 184],
        }
    }

    pub fn parse(s: &str) -> Self {
        let trimmed = s.trim();
        match trimmed.to_lowercase().as_str() {
            "yemek" | "gida" | "food" => Category::Food,
            "ulasim" | "ulaşım" | "transport" => Category::Transport,
            "fatura" | "faturalar" | "bills" => Category::Bills,
            "saglik" | "sağlık" | "health" => Category::Health,
            "eglence" | "eğlence" | "entertainment" => Category::Entertainment,
            "alisveris" | "alışveriş" | "shopping" => Category::Shopping,
            "maas" | "maaş" | "salary" => Category::Salary,
            _ => {
                if trimmed.is_empty() {
                    Category::Other("Genel".to_string())
                } else {
                    Category::Other(trimmed.to_string())
                }
            }
        }
    }

    pub fn guess_from_text(text: &str) -> Self {
        let lower = text.to_lowercase();
        if lower.contains("market")
            || lower.contains("yemek")
            || lower.contains("restoran")
            || lower.contains("kahve")
            || lower.contains("migros")
        {
            Category::Food
        } else if lower.contains("kira")
            || lower.contains("fatura")
            || lower.contains("elektrik")
            || lower.contains("internet")
            || lower.contains("dogalgaz")
            || lower.contains("doğalgaz")
        {
            Category::Bills
        } else if lower.contains("maas") || lower.contains("maaş") || lower.contains("prim") {
            Category::Salary
        } else if lower.contains("yakit")
            || lower.contains("yakıt")
            || lower.contains("ulasim")
            || lower.contains("ulaşım")
            || lower.contains("bilet")
        {
            Category::Transport
        } else if lower.contains("eczane") || lower.contains("hastane") || lower.contains("saglik") {
            Category::Health
        } else if lower.contains("sinema") || lower.contains("konser") || lower.contains("oyun") {
            Category::Entertainment
        } else if lower.contains("giyim") || lower.contains("alisveris") || lower.contains("mağaza")
        {
            Category::Shopping
        } else {
            Category::Other("Genel".to_string())
        }
    }
}

impl fmt::Display for Category {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Category::Food => f.write_str("Yemek"),
            Category::Transport => f.write_str("Ulaşım"),
            Category::Bills => f.write_str("Fatura"),
            Category::Health => f.write_str("Sağlık"),
            Category::Entertainment => f.write_str("Eğlence"),
            Category::Shopping => f.write_str("Alışveriş"),
            Category::Salary => f.write_str("Maaş"),
            Category::Other(name) => f.write_str(name),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountKind {
    Cash,
    Bank,
    CreditCard,
}

impl AccountKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            AccountKind::Cash => "nakit",
            AccountKind::Bank => "banka",
            AccountKind::CreditCard => "kredi_karti",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            AccountKind::Cash => "Nakit",
            AccountKind::Bank => "Banka Hesabı",
            AccountKind::CreditCard => "Kredi Kartı",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "banka" | "bank" => AccountKind::Bank,
            "kredi_karti" | "kredi kartı" | "kart" | "card" => AccountKind::CreditCard,
            _ => AccountKind::Cash,
        }
    }
}

impl fmt::Display for AccountKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Account {
    pub id: u64,
    pub name: String,
    pub kind: AccountKind,
    pub initial_balance: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SavingsGoal {
    pub id: u64,
    pub name: String,
    pub target_amount: f64,
    pub saved_amount: f64,
    pub deadline: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DebtKind {
    Payable,    // Borç (ödeyeceğim)
    Receivable, // Alacak (tahsil edeceğim)
}

impl DebtKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            DebtKind::Payable => "borc",
            DebtKind::Receivable => "alacak",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            DebtKind::Payable => "Borç",
            DebtKind::Receivable => "Alacak",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "alacak" | "receivable" => DebtKind::Receivable,
            _ => DebtKind::Payable,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DebtItem {
    pub id: u64,
    pub counterparty: String,
    pub kind: DebtKind,
    pub total_amount: f64,
    pub paid_amount: f64,
    pub due_date: String,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Transaction {
    pub id: u64,
    pub kind: TxKind,
    pub amount: f64,
    pub category: Category,
    pub date: String,
    pub note: String,
    pub account_id: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BudgetLimit {
    pub category: Category,
    pub monthly_limit: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RecurringRule {
    pub id: u64,
    pub kind: TxKind,
    pub amount: f64,
    pub category: Category,
    pub day_of_month: u32,
    pub note: String,
    pub last_applied_month: Option<String>,
    pub account_id: u64,
}

#[derive(Debug, Clone)]
pub struct Ledger {
    pub next_id: u64,
    pub next_recurring_id: u64,
    pub next_account_id: u64,
    pub next_goal_id: u64,
    pub next_debt_id: u64,
    pub settings: AppSettings,
    pub accounts: Vec<Account>,
    pub goals: Vec<SavingsGoal>,
    pub debts: Vec<DebtItem>,
    pub transactions: Vec<Transaction>,
    pub budgets: Vec<BudgetLimit>,
    pub recurring_rules: Vec<RecurringRule>,
}

impl Default for Ledger {
    fn default() -> Self {
        Self {
            next_id: 1,
            next_recurring_id: 1,
            next_account_id: 2,
            next_goal_id: 1,
            next_debt_id: 1,
            settings: AppSettings::default(),
            accounts: vec![Account {
                id: 1,
                name: "Ana Cüzdan".to_string(),
                kind: AccountKind::Cash,
                initial_balance: 0.0,
            }],
            goals: Vec::new(),
            debts: Vec::new(),
            transactions: Vec::new(),
            budgets: Vec::new(),
            recurring_rules: Vec::new(),
        }
    }
}

impl Ledger {
    pub fn ensure_default_account(&mut self) {
        if self.accounts.is_empty() {
            self.accounts.push(Account {
                id: 1,
                name: "Ana Cüzdan".to_string(),
                kind: AccountKind::Cash,
                initial_balance: 0.0,
            });
            self.next_account_id = self.next_account_id.max(2);
        }
    }

    pub fn account_name(&self, id: u64) -> String {
        self.accounts
            .iter()
            .find(|a| a.id == id)
            .map(|a| a.name.clone())
            .unwrap_or_else(|| "Ana Cüzdan".to_string())
    }

    pub fn account_balance(&self, id: u64) -> f64 {
        let init = self
            .accounts
            .iter()
            .find(|a| a.id == id)
            .map(|a| a.initial_balance)
            .unwrap_or(0.0);
        let delta: f64 = self
            .transactions
            .iter()
            .filter(|tx| tx.account_id == id)
            .map(|tx| match tx.kind {
                TxKind::Income => tx.amount,
                TxKind::Expense => -tx.amount,
            })
            .sum();
        init + delta
    }

    pub fn add_account(&mut self, name: String, kind: AccountKind, initial_balance: f64) -> u64 {
        let id = self.next_account_id;
        self.next_account_id += 1;
        self.accounts.push(Account {
            id,
            name,
            kind,
            initial_balance,
        });
        id
    }

    pub fn transfer(
        &mut self,
        from_id: u64,
        to_id: u64,
        amount: f64,
        date: String,
        note: String,
    ) {
        let from_name = self.account_name(from_id);
        let to_name = self.account_name(to_id);
        let suffix = if note.is_empty() {
            String::new()
        } else {
            format!(" ({note})")
        };
        self.add_transaction_in_account(
            TxKind::Expense,
            amount,
            Category::Other("Transfer".to_string()),
            date.clone(),
            format!("Transfer -> {to_name}{suffix}"),
            from_id,
        );
        self.add_transaction_in_account(
            TxKind::Income,
            amount,
            Category::Other("Transfer".to_string()),
            date,
            format!("Transfer <- {from_name}{suffix}"),
            to_id,
        );
    }

    pub fn add_goal(&mut self, name: String, target_amount: f64, deadline: String) -> u64 {
        let id = self.next_goal_id;
        self.next_goal_id += 1;
        self.goals.push(SavingsGoal {
            id,
            name,
            target_amount,
            saved_amount: 0.0,
            deadline,
        });
        id
    }

    pub fn contribute_goal(&mut self, goal_id: u64, amount: f64) -> bool {
        if let Some(g) = self.goals.iter_mut().find(|g| g.id == goal_id) {
            g.saved_amount = (g.saved_amount + amount).max(0.0);
            true
        } else {
            false
        }
    }

    pub fn delete_goal(&mut self, goal_id: u64) -> bool {
        if let Some(pos) = self.goals.iter().position(|g| g.id == goal_id) {
            self.goals.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn add_debt(
        &mut self,
        counterparty: String,
        kind: DebtKind,
        total_amount: f64,
        due_date: String,
        note: String,
    ) -> u64 {
        let id = self.next_debt_id;
        self.next_debt_id += 1;
        self.debts.push(DebtItem {
            id,
            counterparty,
            kind,
            total_amount,
            paid_amount: 0.0,
            due_date,
            note,
        });
        id
    }

    pub fn pay_debt(&mut self, debt_id: u64, amount: f64) -> bool {
        if let Some(d) = self.debts.iter_mut().find(|d| d.id == debt_id) {
            d.paid_amount = (d.paid_amount + amount).min(d.total_amount);
            true
        } else {
            false
        }
    }

    pub fn delete_debt(&mut self, debt_id: u64) -> bool {
        if let Some(pos) = self.debts.iter().position(|d| d.id == debt_id) {
            self.debts.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn add_transaction_in_account(
        &mut self,
        kind: TxKind,
        amount: f64,
        category: Category,
        date: String,
        note: String,
        account_id: u64,
    ) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.transactions.push(Transaction {
            id,
            kind,
            amount,
            category,
            date,
            note,
            account_id,
        });
        id
    }

    pub fn update_transaction(
        &mut self,
        id: u64,
        kind: TxKind,
        amount: f64,
        category: Category,
        date: String,
        note: String,
        account_id: u64,
    ) -> bool {
        if let Some(tx) = self.transactions.iter_mut().find(|t| t.id == id) {
            tx.kind = kind;
            tx.amount = amount;
            tx.category = category;
            tx.date = date;
            tx.note = note;
            tx.account_id = account_id;
            true
        } else {
            false
        }
    }

    pub fn delete_transaction(&mut self, id: u64) -> bool {
        if let Some(pos) = self.transactions.iter().position(|tx| tx.id == id) {
            self.transactions.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn set_budget(&mut self, category: Category, monthly_limit: f64) {
        if let Some(existing) = self.budgets.iter_mut().find(|b| b.category == category) {
            existing.monthly_limit = monthly_limit;
        } else {
            self.budgets.push(BudgetLimit {
                category,
                monthly_limit,
            });
        }
    }

    pub fn delete_budget(&mut self, category: &Category) {
        self.budgets.retain(|b| &b.category != category);
    }

    pub fn budget_for(&self, category: &Category) -> Option<f64> {
        self.budgets
            .iter()
            .find(|b| &b.category == category)
            .map(|b| b.monthly_limit)
    }

    pub fn add_recurring(
        &mut self,
        kind: TxKind,
        amount: f64,
        category: Category,
        day_of_month: u32,
        note: String,
        account_id: u64,
    ) -> u64 {
        let id = self.next_recurring_id;
        self.next_recurring_id += 1;
        self.recurring_rules.push(RecurringRule {
            id,
            kind,
            amount,
            category,
            day_of_month,
            note,
            last_applied_month: None,
            account_id,
        });
        id
    }

    pub fn delete_recurring(&mut self, id: u64) -> bool {
        if let Some(pos) = self.recurring_rules.iter().position(|r| r.id == id) {
            self.recurring_rules.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn apply_recurring_for_month(&mut self, month: &str) -> usize {
        let mut pending = Vec::new();
        for rule in &mut self.recurring_rules {
            if rule.last_applied_month.as_deref() == Some(month) {
                continue;
            }
            let date = format!("{month}-{:02}", rule.day_of_month);
            let note = if rule.note.is_empty() {
                "Tekrarlayan işlem".to_string()
            } else {
                format!("{} (Tekrarlayan)", rule.note)
            };
            pending.push((
                rule.kind,
                rule.amount,
                rule.category.clone(),
                date,
                note,
                rule.account_id,
            ));
            rule.last_applied_month = Some(month.to_string());
        }
        let count = pending.len();
        for (kind, amount, category, date, note, account_id) in pending {
            self.add_transaction_in_account(kind, amount, category, date, note, account_id);
        }
        count
    }

    pub fn summary(&self, month_filter: &str) -> (f64, f64, Vec<(Category, f64, Option<f64>)>) {
        let mut income = 0.0;
        let mut expense = 0.0;
        let mut by_cat: BTreeMap<Category, f64> = BTreeMap::new();
        let m = month_filter.trim();

        for tx in &self.transactions {
            if !m.is_empty() && !tx.date.starts_with(m) {
                continue;
            }
            match tx.kind {
                TxKind::Income => income += tx.amount,
                TxKind::Expense => {
                    expense += tx.amount;
                    *by_cat.entry(tx.category.clone()).or_insert(0.0) += tx.amount;
                }
            }
        }

        let mut list: Vec<(Category, f64, Option<f64>)> = by_cat
            .into_iter()
            .map(|(cat, spent)| {
                let limit = self.budget_for(&cat);
                (cat, spent, limit)
            })
            .collect();

        list.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        (income, expense, list)
    }

    /// 0..100 arası finansal sağlık puanı ve kısa durum metni döndürür.
    pub fn financial_health_score(&self, month_filter: &str) -> (u32, &'static str) {
        let (income, expense, breakdown) = self.summary(month_filter);
        if income <= 0.0 && expense <= 0.0 {
            return (70, "Veri Bekleniyor");
        }

        let mut score = 50.0_f64;

        // 1) Tasarruf oranı katkısı (-25 .. +30)
        if income > 0.0 {
            let rate = ((income - expense) / income) * 100.0;
            let target = self.settings.savings_target_pct.max(1.0);
            if rate >= target {
                score += 30.0;
            } else if rate > 0.0 {
                score += 30.0 * (rate / target);
            } else {
                score -= 25.0;
            }
        }

        // 2) Bütçe uyumu (+20 veya her aşım için -10)
        let exceeded = breakdown
            .iter()
            .filter(|(_, spent, lim)| lim.map_or(false, |l| *spent > l))
            .count();
        if exceeded == 0 {
            score += 20.0;
        } else {
            score -= (exceeded as f64) * 10.0;
        }

        let final_score = score.clamp(0.0, 100.0).round() as u32;
        let label = match final_score {
            85..=100 => "Mükemmel",
            65..=84 => "Sağlıklı",
            45..=64 => "Dengeli",
            _ => "Dikkat Gerekli",
        };
        (final_score, label)
    }

    pub fn monthly_series(&self, max_months: usize) -> Vec<(String, f64, f64)> {
        let mut map: BTreeMap<String, (f64, f64)> = BTreeMap::new();
        for tx in &self.transactions {
            if tx.date.len() < 7 {
                continue;
            }
            let month = tx.date[0..7].to_string();
            let entry = map.entry(month).or_insert((0.0, 0.0));
            match tx.kind {
                TxKind::Income => entry.0 += tx.amount,
                TxKind::Expense => entry.1 += tx.amount,
            }
        }
        let mut series: Vec<(String, f64, f64)> =
            map.into_iter().map(|(m, (inc, exp))| (m, inc, exp)).collect();
        if series.len() > max_months {
            series = series.split_off(series.len() - max_months);
        }
        series
    }

    pub fn cumulative_net_series(&self, max_months: usize) -> Vec<(String, f64)> {
        let monthly = self.monthly_series(120);
        let mut running = 0.0;
        let mut series: Vec<(String, f64)> = monthly
            .into_iter()
            .map(|(m, inc, exp)| {
                running += inc - exp;
                (m, running)
            })
            .collect();
        if series.len() > max_months {
            series = series.split_off(series.len() - max_months);
        }
        series
    }

    pub fn load_sample_data(&mut self) {
        let bank_id = self.add_account("Ziraat Bankası".to_string(), AccountKind::Bank, 15000.0);
        let card_id = self.add_account("Kredi Kartı".to_string(), AccountKind::CreditCard, 0.0);

        self.add_transaction_in_account(
            TxKind::Income,
            42000.0,
            Category::Salary,
            "2026-10-01".to_string(),
            "Ekim maaşı".to_string(),
            bank_id,
        );
        self.add_transaction_in_account(
            TxKind::Expense,
            12500.0,
            Category::Bills,
            "2026-10-05".to_string(),
            "Kira ve aidat".to_string(),
            bank_id,
        );
        self.add_transaction_in_account(
            TxKind::Expense,
            4300.0,
            Category::Food,
            "2026-10-14".to_string(),
            "Market alışverişi".to_string(),
            card_id,
        );
        self.add_transaction_in_account(
            TxKind::Income,
            42000.0,
            Category::Salary,
            "2026-11-01".to_string(),
            "Kasım maaşı".to_string(),
            bank_id,
        );
        self.add_transaction_in_account(
            TxKind::Expense,
            12800.0,
            Category::Bills,
            "2026-11-05".to_string(),
            "Kira + doğalgaz".to_string(),
            bank_id,
        );
        self.add_transaction_in_account(
            TxKind::Expense,
            3900.0,
            Category::Food,
            "2026-11-12".to_string(),
            "Market ve restoran".to_string(),
            card_id,
        );
        self.add_transaction_in_account(
            TxKind::Expense,
            2400.0,
            Category::Entertainment,
            "2026-11-22".to_string(),
            "Konser ve sinema".to_string(),
            card_id,
        );
        self.add_transaction_in_account(
            TxKind::Income,
            45000.0,
            Category::Salary,
            "2026-12-01".to_string(),
            "Aralık maaşı".to_string(),
            bank_id,
        );
        self.add_transaction_in_account(
            TxKind::Expense,
            13100.0,
            Category::Bills,
            "2026-12-03".to_string(),
            "Kira ve faturalar".to_string(),
            bank_id,
        );
        self.add_transaction_in_account(
            TxKind::Expense,
            5150.0,
            Category::Food,
            "2026-12-06".to_string(),
            "Haftalık market".to_string(),
            card_id,
        );
        self.add_transaction_in_account(
            TxKind::Expense,
            1450.0,
            Category::Transport,
            "2026-12-07".to_string(),
            "Yakıt ve ulaşım".to_string(),
            1,
        );
        self.add_transaction_in_account(
            TxKind::Expense,
            3200.0,
            Category::Shopping,
            "2026-12-08".to_string(),
            "Kışlık mont".to_string(),
            card_id,
        );

        self.set_budget(Category::Food, 5000.0);
        self.set_budget(Category::Bills, 14000.0);
        self.set_budget(Category::Shopping, 4000.0);

        self.add_recurring(
            TxKind::Income,
            45000.0,
            Category::Salary,
            1,
            "Aylık Maaş".to_string(),
            bank_id,
        );
        self.add_recurring(
            TxKind::Expense,
            12500.0,
            Category::Bills,
            5,
            "Ev Kirası".to_string(),
            bank_id,
        );
        self.add_recurring(
            TxKind::Expense,
            890.0,
            Category::Bills,
            15,
            "Fiber İnternet".to_string(),
            card_id,
        );

        let g1 = self.add_goal("Acil Durum Fonu".to_string(), 100000.0, "2027-06-01".to_string());
        self.contribute_goal(g1, 35000.0);
        let g2 = self.add_goal("Yeni MacBook".to_string(), 65000.0, "2027-03-01".to_string());
        self.contribute_goal(g2, 22000.0);

        let d1 = self.add_debt(
            "Kredi Kartı Taksit".to_string(),
            DebtKind::Payable,
            12000.0,
            "2027-02-15".to_string(),
            "Telefon taksiti".to_string(),
        );
        self.pay_debt(d1, 4000.0);
        self.add_debt(
            "Ahmet'ten Alacak".to_string(),
            DebtKind::Receivable,
            3500.0,
            "2026-12-25".to_string(),
            "Ortak tatil payı".to_string(),
        );
    }
}
