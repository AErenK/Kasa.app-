use std::fs;
use std::path::{Path, PathBuf};

use crate::model::{
    AccentChoice, Account, AccountKind, BudgetLimit, Category, Currency, DebtItem, DebtKind,
    Ledger, RecurringRule, SavingsGoal, Transaction, TxKind,
};

pub fn resolve_data_path() -> PathBuf {
    let local = PathBuf::from("kasa_data.db");
    if local.exists() {
        return local;
    }
    if let Ok(home) = std::env::var("HOME") {
        let docs_dir = PathBuf::from(home).join("Documents").join("KasaFinans");
        if fs::create_dir_all(&docs_dir).is_ok() {
            return docs_dir.join("kasa_data.db");
        }
    }
    local
}

fn escape_field(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(ch),
        }
    }
    out
}

fn unescape_field(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('\\') => out.push('\\'),
                Some('t') => out.push('\t'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

pub fn load_ledger(path: &Path) -> Result<Ledger, String> {
    if !path.exists() {
        return Ok(Ledger::default());
    }

    let content = fs::read_to_string(path).map_err(|e| format!("Dosya okunamadı: {e}"))?;
    let mut ledger = Ledger {
        accounts: Vec::new(),
        ..Default::default()
    };
    let mut max_tx_id = 0u64;
    let mut max_rec_id = 0u64;
    let mut max_acc_id = 0u64;
    let mut max_goal_id = 0u64;
    let mut max_debt_id = 0u64;

    for (idx, line) in content.lines().enumerate() {
        let line_no = idx + 1;
        if line.trim().is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('\t').collect();
        match parts.first().copied() {
            Some("KASA_V1") | Some("KASA_V2") | Some("KASA_V3") => {
                if let Some(id_str) = parts.get(1) {
                    ledger.next_id = id_str
                        .parse::<u64>()
                        .map_err(|_| format!("Satır {line_no}: Geçersiz next_id"))?;
                }
                if let Some(rec_str) = parts.get(2) {
                    ledger.next_recurring_id = rec_str.parse::<u64>().unwrap_or(1);
                }
                if let Some(acc_str) = parts.get(3) {
                    ledger.next_account_id = acc_str.parse::<u64>().unwrap_or(2);
                }
                if let Some(goal_str) = parts.get(4) {
                    ledger.next_goal_id = goal_str.parse::<u64>().unwrap_or(1);
                }
                if let Some(debt_str) = parts.get(5) {
                    ledger.next_debt_id = debt_str.parse::<u64>().unwrap_or(1);
                }
            }
            Some("SETTINGS") => {
                if parts.len() >= 7 {
                    ledger.settings.dark_mode = parts[1] == "1";
                    ledger.settings.accent = AccentChoice::parse(parts[2]);
                    ledger.settings.currency = Currency::parse(parts[3]);
                    ledger.settings.savings_target_pct =
                        parts[4].parse::<f64>().unwrap_or(20.0).clamp(1.0, 90.0);
                    ledger.settings.ui_scale =
                        parts[5].parse::<f32>().unwrap_or(1.0).clamp(0.85, 1.35);
                    ledger.settings.auto_apply_recurring = parts[6] == "1";
                }
            }
            Some("ACCOUNT") => {
                if parts.len() == 5 {
                    let id = parts[1].parse::<u64>().unwrap_or(1);
                    let name = unescape_field(parts[2]);
                    let kind = AccountKind::parse(parts[3]);
                    let initial_balance = parts[4].parse::<f64>().unwrap_or(0.0);
                    max_acc_id = max_acc_id.max(id);
                    ledger.accounts.push(Account {
                        id,
                        name,
                        kind,
                        initial_balance,
                    });
                }
            }
            Some("GOAL") => {
                if parts.len() == 6 {
                    let id = parts[1].parse::<u64>().unwrap_or(1);
                    let name = unescape_field(parts[2]);
                    let target_amount = parts[3].parse::<f64>().unwrap_or(0.0);
                    let saved_amount = parts[4].parse::<f64>().unwrap_or(0.0);
                    let deadline = parts[5].to_string();
                    max_goal_id = max_goal_id.max(id);
                    ledger.goals.push(SavingsGoal {
                        id,
                        name,
                        target_amount,
                        saved_amount,
                        deadline,
                    });
                }
            }
            Some("DEBT") => {
                if parts.len() == 8 {
                    let id = parts[1].parse::<u64>().unwrap_or(1);
                    let counterparty = unescape_field(parts[2]);
                    let kind = DebtKind::parse(parts[3]);
                    let total_amount = parts[4].parse::<f64>().unwrap_or(0.0);
                    let paid_amount = parts[5].parse::<f64>().unwrap_or(0.0);
                    let due_date = parts[6].to_string();
                    let note = unescape_field(parts[7]);
                    max_debt_id = max_debt_id.max(id);
                    ledger.debts.push(DebtItem {
                        id,
                        counterparty,
                        kind,
                        total_amount,
                        paid_amount,
                        due_date,
                        note,
                    });
                }
            }
            Some("BUDGET") => {
                if parts.len() == 3 {
                    let category = Category::parse(&unescape_field(parts[1]));
                    let monthly_limit = parts[2]
                        .parse::<f64>()
                        .map_err(|_| format!("Satır {line_no}: Geçersiz bütçe"))?;
                    ledger.budgets.push(BudgetLimit {
                        category,
                        monthly_limit,
                    });
                }
            }
            Some("RECURRING") => {
                if parts.len() == 8 || parts.len() == 9 {
                    let id = parts[1]
                        .parse::<u64>()
                        .map_err(|_| format!("Satır {line_no}: Geçersiz kural ID"))?;
                    let kind = TxKind::parse(parts[2])?;
                    let amount = parts[3]
                        .parse::<f64>()
                        .map_err(|_| format!("Satır {line_no}: Geçersiz kural tutarı"))?;
                    let category = Category::parse(&unescape_field(parts[4]));
                    let day_of_month = parts[5]
                        .parse::<u32>()
                        .map_err(|_| format!("Satır {line_no}: Geçersiz gün"))?;
                    let last_applied_month = if parts[6].is_empty() {
                        None
                    } else {
                        Some(parts[6].to_string())
                    };
                    let note = unescape_field(parts[7]);
                    let account_id = parts.get(8).and_then(|s| s.parse::<u64>().ok()).unwrap_or(1);
                    max_rec_id = max_rec_id.max(id);
                    ledger.recurring_rules.push(RecurringRule {
                        id,
                        kind,
                        amount,
                        category,
                        day_of_month,
                        note,
                        last_applied_month,
                        account_id,
                    });
                }
            }
            Some("TX") => {
                if parts.len() == 7 || parts.len() == 8 {
                    let id = parts[1]
                        .parse::<u64>()
                        .map_err(|_| format!("Satır {line_no}: Geçersiz ID"))?;
                    let kind = TxKind::parse(parts[2])?;
                    let amount = parts[3]
                        .parse::<f64>()
                        .map_err(|_| format!("Satır {line_no}: Geçersiz tutar"))?;
                    let category = Category::parse(&unescape_field(parts[4]));
                    let date = parts[5].to_string();
                    let note = unescape_field(parts[6]);
                    let account_id = parts.get(7).and_then(|s| s.parse::<u64>().ok()).unwrap_or(1);
                    max_tx_id = max_tx_id.max(id);
                    ledger.transactions.push(Transaction {
                        id,
                        kind,
                        amount,
                        category,
                        date,
                        note,
                        account_id,
                    });
                }
            }
            _ => {}
        }
    }

    ledger.ensure_default_account();
    ledger.next_id = ledger.next_id.max(max_tx_id + 1);
    ledger.next_recurring_id = ledger.next_recurring_id.max(max_rec_id + 1);
    ledger.next_account_id = ledger.next_account_id.max(max_acc_id + 1);
    ledger.next_goal_id = ledger.next_goal_id.max(max_goal_id + 1);
    ledger.next_debt_id = ledger.next_debt_id.max(max_debt_id + 1);

    Ok(ledger)
}

pub fn save_ledger(path: &Path, ledger: &Ledger) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = fs::create_dir_all(parent);
        }
    }

    let mut out = String::new();
    out.push_str(&format!(
        "KASA_V3\t{}\t{}\t{}\t{}\t{}\n",
        ledger.next_id,
        ledger.next_recurring_id,
        ledger.next_account_id,
        ledger.next_goal_id,
        ledger.next_debt_id
    ));

    let s = &ledger.settings;
    out.push_str(&format!(
        "SETTINGS\t{}\t{}\t{}\t{:.1}\t{:.2}\t{}\n",
        if s.dark_mode { "1" } else { "0" },
        s.accent.code(),
        s.currency.code(),
        s.savings_target_pct,
        s.ui_scale,
        if s.auto_apply_recurring { "1" } else { "0" },
    ));

    for acc in &ledger.accounts {
        out.push_str(&format!(
            "ACCOUNT\t{}\t{}\t{}\t{:.2}\n",
            acc.id,
            escape_field(&acc.name),
            acc.kind.as_str(),
            acc.initial_balance
        ));
    }

    for g in &ledger.goals {
        out.push_str(&format!(
            "GOAL\t{}\t{}\t{:.2}\t{:.2}\t{}\n",
            g.id,
            escape_field(&g.name),
            g.target_amount,
            g.saved_amount,
            g.deadline
        ));
    }

    for d in &ledger.debts {
        out.push_str(&format!(
            "DEBT\t{}\t{}\t{}\t{:.2}\t{:.2}\t{}\t{}\n",
            d.id,
            escape_field(&d.counterparty),
            d.kind.as_str(),
            d.total_amount,
            d.paid_amount,
            d.due_date,
            escape_field(&d.note)
        ));
    }

    for b in &ledger.budgets {
        out.push_str(&format!(
            "BUDGET\t{}\t{:.2}\n",
            escape_field(&b.category.to_string()),
            b.monthly_limit
        ));
    }

    for r in &ledger.recurring_rules {
        out.push_str(&format!(
            "RECURRING\t{}\t{}\t{:.2}\t{}\t{}\t{}\t{}\t{}\n",
            r.id,
            r.kind.as_str(),
            r.amount,
            escape_field(&r.category.to_string()),
            r.day_of_month,
            r.last_applied_month.as_deref().unwrap_or(""),
            escape_field(&r.note),
            r.account_id
        ));
    }

    for tx in &ledger.transactions {
        out.push_str(&format!(
            "TX\t{}\t{}\t{:.2}\t{}\t{}\t{}\t{}\n",
            tx.id,
            tx.kind.as_str(),
            tx.amount,
            escape_field(&tx.category.to_string()),
            tx.date,
            escape_field(&tx.note),
            tx.account_id
        ));
    }

    fs::write(path, out).map_err(|e| format!("Dosya yazılamadı: {e}"))?;
    Ok(())
}

pub fn create_backup(data_path: &Path, ledger: &Ledger, today: &str) -> Result<PathBuf, String> {
    let parent = data_path.parent().unwrap_or_else(|| Path::new("."));
    let backup_path = parent.join(format!("kasa_yedek_{today}.db"));
    save_ledger(&backup_path, ledger)?;
    Ok(backup_path)
}

pub fn export_csv(path: &Path, ledger: &Ledger) -> Result<(), String> {
    let mut out = String::from("id,tur,tutar,kategori,tarih,hesap,not\n");
    for tx in &ledger.transactions {
        let escaped_note = tx.note.replace('"', "\"\"");
        let escaped_cat = tx.category.to_string().replace('"', "\"\"");
        let acc_name = ledger.account_name(tx.account_id).replace('"', "\"\"");
        out.push_str(&format!(
            "{},{},{:.2},\"{}\",{},\"{}\",\"{}\"\n",
            tx.id,
            tx.kind.as_str(),
            tx.amount,
            escaped_cat,
            tx.date,
            acc_name,
            escaped_note
        ));
    }
    fs::write(path, out).map_err(|e| format!("CSV yazılamadı: {e}"))?;
    Ok(())
}

pub fn import_csv(path: &Path, ledger: &mut Ledger, default_account_id: u64) -> Result<usize, String> {
    let content = fs::read_to_string(path).map_err(|e| format!("CSV okunamadı: {e}"))?;
    let mut imported = 0usize;

    for (idx, raw_line) in content.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if idx == 0
            && (line.to_lowercase().contains("tutar")
                || line.to_lowercase().contains("tarih")
                || line.to_lowercase().contains("amount"))
        {
            continue;
        }

        let sep = if line.contains(';') { ';' } else { ',' };
        let cols: Vec<String> = split_csv_line(line, sep);

        if cols.len() >= 5
            && (cols[1].eq_ignore_ascii_case("gelir") || cols[1].eq_ignore_ascii_case("gider"))
        {
            if let (Ok(kind), Ok(amount)) = (
                TxKind::parse(&cols[1]),
                cols[2].replace(',', ".").parse::<f64>(),
            ) {
                let category = Category::parse(&cols[3]);
                let date = cols[4].trim().to_string();
                let note = cols.last().cloned().unwrap_or_default();
                if amount > 0.0 && date.len() == 10 {
                    ledger.add_transaction_in_account(
                        kind,
                        amount,
                        category,
                        date,
                        note,
                        default_account_id,
                    );
                    imported += 1;
                }
            }
        } else if cols.len() >= 3 {
            let date = cols[0].trim().to_string();
            let desc = cols[1].trim().to_string();
            let raw_amt = cols[2].trim().replace(',', ".");
            if let Ok(val) = raw_amt.parse::<f64>() {
                if val.abs() > 0.0 && date.len() == 10 {
                    let kind = if val < 0.0 {
                        TxKind::Expense
                    } else {
                        TxKind::Income
                    };
                    let category = Category::guess_from_text(&desc);
                    ledger.add_transaction_in_account(
                        kind,
                        val.abs(),
                        category,
                        date,
                        desc,
                        default_account_id,
                    );
                    imported += 1;
                }
            }
        }
    }

    Ok(imported)
}

pub fn create_sample_bank_csv(path: &Path) -> Result<(), String> {
    let sample = "\
tarih;aciklama;tutar
2026-12-02;Migros Market Alisverisi;-845.50
2026-12-04;Elektrik Faturasi Otomatik Odeme;-620.00
2026-12-06;Freelance Proje Geliri;7500.00
2026-12-08;Akaryakit Istasyonu;-1150.00
";
    fs::write(path, sample).map_err(|e| format!("Örnek CSV oluşturulamadı: {e}"))?;
    Ok(())
}

fn split_csv_line(line: &str, sep: char) -> Vec<String> {
    let mut result = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '"' {
            if in_quotes && chars.peek() == Some(&'"') {
                current.push('"');
                chars.next();
            } else {
                in_quotes = !in_quotes;
            }
        } else if ch == sep && !in_quotes {
            result.push(current.trim().to_string());
            current.clear();
        } else {
            current.push(ch);
        }
    }
    result.push(current.trim().to_string());
    result
}
