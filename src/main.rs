mod charts;
mod model;
mod storage;
mod theme;

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use charts::{
    draw_donut_chart, draw_kpi_card, draw_monthly_bar_chart, draw_net_balance_line_chart,
};
use eframe::egui::{self, Color32, Key, Rounding};
use model::{AccentChoice, AccountKind, Category, Currency, DebtKind, Ledger, Transaction, TxKind};
use storage::{
    create_backup, create_sample_bank_csv, export_csv, import_csv, load_ledger, resolve_data_path,
    save_ledger,
};
use theme::{apply_theme, card_frame, draw_app_logo, draw_badge, primary_button, Palette};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Dashboard,
    Transactions,
    AccountsAndGoals,
    Debts,
    BudgetsAndCalendar,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KindFilter {
    All,
    Income,
    Expense,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SortMode {
    Newest,
    Oldest,
    HighestAmount,
    LowestAmount,
}

impl SortMode {
    fn label(&self) -> &'static str {
        match self {
            SortMode::Newest => "En Yeni",
            SortMode::Oldest => "En Eski",
            SortMode::HighestAmount => "En Yüksek Tutar",
            SortMode::LowestAmount => "En Düşük Tutar",
        }
    }
}

struct EditModal {
    id: u64,
    kind: TxKind,
    amount: String,
    category: Category,
    date: String,
    note: String,
    account_id: u64,
}

struct KasaApp {
    data_path: PathBuf,
    ledger: Ledger,
    active_tab: Tab,

    // Sol panel: Hızlı işlem formu
    form_kind: TxKind,
    form_amount: String,
    form_category: Category,
    form_custom_category: String,
    form_use_custom_cat: bool,
    form_date: String,
    form_note: String,
    form_account_id: u64,

    // Hesap & Transfer formları
    acc_name: String,
    acc_kind: AccountKind,
    acc_initial: String,
    transfer_from: u64,
    transfer_to: u64,
    transfer_amount: String,
    transfer_note: String,

    // Birikim hedefi formu
    goal_name: String,
    goal_target: String,
    goal_deadline: String,
    goal_contrib_inputs: HashMap<u64, String>,

    // Borç / Alacak formu
    debt_counterparty: String,
    debt_kind: DebtKind,
    debt_amount: String,
    debt_due: String,
    debt_note: String,
    debt_pay_inputs: HashMap<u64, String>,

    // Bütçe limiti formu
    budget_category: Category,
    budget_amount: String,

    // Tekrarlayan kural formu
    rec_kind: TxKind,
    rec_amount: String,
    rec_category: Category,
    rec_day: String,
    rec_note: String,
    rec_account_id: u64,

    // Filtreler ve sıralama
    month_filter: String,
    search_query: String,
    kind_filter: KindFilter,
    category_filter: Option<Category>,
    account_filter: Option<u64>,
    sort_mode: SortMode,

    // CSV içe aktarma
    import_csv_path: String,

    // Düzenleme penceresi & sıfırlama onayı
    edit_modal: Option<EditModal>,
    confirm_reset: bool,

    // Durum çubuğu
    status_msg: String,
}

impl KasaApp {
    fn new(data_path: PathBuf) -> Self {
        let mut ledger = load_ledger(&data_path).unwrap_or_default();
        ledger.ensure_default_account();

        let mut startup_msg = "Hazır. (Kısayollar: Cmd/Ctrl + 1..6 ile sekmeler)".to_string();
        if ledger.settings.auto_apply_recurring {
            let month = current_yyyy_mm();
            let applied = ledger.apply_recurring_for_month(&month);
            if applied > 0 {
                let _ = save_ledger(&data_path, &ledger);
                startup_msg = format!("{month} için {applied} tekrarlayan işlem otomatik eklendi.");
            }
        }

        let default_acc = ledger.accounts.first().map(|a| a.id).unwrap_or(1);
        let second_acc = ledger.accounts.get(1).map(|a| a.id).unwrap_or(default_acc);
        let today = today_yyyy_mm_dd();

        Self {
            data_path,
            ledger,
            active_tab: Tab::Dashboard,
            form_kind: TxKind::Expense,
            form_amount: String::new(),
            form_category: Category::Food,
            form_custom_category: String::new(),
            form_use_custom_cat: false,
            form_date: today,
            form_note: String::new(),
            form_account_id: default_acc,
            acc_name: String::new(),
            acc_kind: AccountKind::Bank,
            acc_initial: "0".to_string(),
            transfer_from: default_acc,
            transfer_to: second_acc,
            transfer_amount: String::new(),
            transfer_note: String::new(),
            goal_name: String::new(),
            goal_target: String::new(),
            goal_deadline: "2027-06-01".to_string(),
            goal_contrib_inputs: HashMap::new(),
            debt_counterparty: String::new(),
            debt_kind: DebtKind::Payable,
            debt_amount: String::new(),
            debt_due: "2027-01-15".to_string(),
            debt_note: String::new(),
            debt_pay_inputs: HashMap::new(),
            budget_category: Category::Food,
            budget_amount: String::new(),
            rec_kind: TxKind::Expense,
            rec_amount: String::new(),
            rec_category: Category::Bills,
            rec_day: "1".to_string(),
            rec_note: String::new(),
            rec_account_id: default_acc,
            month_filter: String::new(),
            search_query: String::new(),
            kind_filter: KindFilter::All,
            category_filter: None,
            account_filter: None,
            sort_mode: SortMode::Newest,
            import_csv_path: "ornek_ekstre.csv".to_string(),
            edit_modal: None,
            confirm_reset: false,
            status_msg: startup_msg,
        }
    }

    fn persist(&mut self) {
        if let Err(err) = save_ledger(&self.data_path, &self.ledger) {
            self.status_msg = format!("Kayıt hatası: {err}");
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        ctx.input(|i| {
            let cmd = i.modifiers.command || i.modifiers.ctrl;
            if cmd && i.key_pressed(Key::Num1) {
                self.active_tab = Tab::Dashboard;
            } else if cmd && i.key_pressed(Key::Num2) {
                self.active_tab = Tab::Transactions;
            } else if cmd && i.key_pressed(Key::Num3) {
                self.active_tab = Tab::AccountsAndGoals;
            } else if cmd && i.key_pressed(Key::Num4) {
                self.active_tab = Tab::Debts;
            } else if cmd && i.key_pressed(Key::Num5) {
                self.active_tab = Tab::BudgetsAndCalendar;
            } else if cmd && i.key_pressed(Key::Num6) {
                self.active_tab = Tab::Settings;
            } else if i.key_pressed(Key::Escape) {
                self.edit_modal = None;
            }
        });
    }

    fn add_transaction_from_form(&mut self) {
        let Ok(amount) = self.form_amount.trim().replace(',', ".").parse::<f64>() else {
            self.status_msg = "Geçerli bir tutar girin (ör. 250.50).".to_string();
            return;
        };
        if amount <= 0.0 || !amount.is_finite() {
            self.status_msg = "Tutar sıfırdan büyük olmalıdır.".to_string();
            return;
        }
        let date = self.form_date.trim().to_string();
        if !is_valid_date(&date) {
            self.status_msg = "Tarih YYYY-AA-GG formatında olmalıdır.".to_string();
            return;
        }
        let category = if self.form_use_custom_cat {
            Category::parse(&self.form_custom_category)
        } else {
            self.form_category.clone()
        };
        let note = self.form_note.trim().to_string();

        let id = self.ledger.add_transaction_in_account(
            self.form_kind,
            amount,
            category.clone(),
            date,
            note,
            self.form_account_id,
        );
        self.persist();
        self.form_amount.clear();
        self.form_note.clear();
        let formatted = self.ledger.settings.currency.format(amount);
        self.status_msg = format!("İşlem eklendi (#{id}): {category} — {formatted}");
    }

    fn update_budget_from_form(&mut self) {
        let Ok(limit) = self.budget_amount.trim().replace(',', ".").parse::<f64>() else {
            self.status_msg = "Geçerli bir limit tutarı girin.".to_string();
            return;
        };
        if limit <= 0.0 || !limit.is_finite() {
            self.status_msg = "Limit sıfırdan büyük olmalıdır.".to_string();
            return;
        }
        self.ledger.set_budget(self.budget_category.clone(), limit);
        self.persist();
        self.budget_amount.clear();
        let formatted = self.ledger.settings.currency.format(limit);
        self.status_msg = format!(
            "Bütçe limiti güncellendi: {} -> {formatted}",
            self.budget_category
        );
    }

    fn add_recurring_from_form(&mut self) {
        let Ok(amount) = self.rec_amount.trim().replace(',', ".").parse::<f64>() else {
            self.status_msg = "Geçerli bir tekrarlayan tutar girin.".to_string();
            return;
        };
        if amount <= 0.0 || !amount.is_finite() {
            self.status_msg = "Tutar sıfırdan büyük olmalıdır.".to_string();
            return;
        }
        let Ok(day) = self.rec_day.trim().parse::<u32>() else {
            self.status_msg = "Gün 1 ile 28 arasında bir sayı olmalıdır.".to_string();
            return;
        };
        if !(1..=28).contains(&day) {
            self.status_msg = "Gün 1 ile 28 arasında olmalıdır.".to_string();
            return;
        }
        let note = self.rec_note.trim().to_string();
        let id = self.ledger.add_recurring(
            self.rec_kind,
            amount,
            self.rec_category.clone(),
            day,
            note,
            self.rec_account_id,
        );
        self.persist();
        self.rec_amount.clear();
        self.rec_note.clear();
        self.status_msg = format!("Tekrarlayan kural eklendi (#{id}).");
    }
}

fn nav_pill(ui: &mut egui::Ui, p: &Palette, current: &mut Tab, target: Tab, label: &str) {
    let active = *current == target;
    let fill = if active { p.accent } else { Color32::TRANSPARENT };
    let text_color = if active { Color32::WHITE } else { p.text_muted };
    let btn = egui::Button::new(egui::RichText::new(label).strong().color(text_color))
        .fill(fill)
        .rounding(Rounding::same(8.0));
    if ui.add(btn).clicked() {
        *current = target;
    }
}

impl eframe::App for KasaApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_shortcuts(ctx);
        let p = apply_theme(ctx, &self.ledger.settings);
        let cur = self.ledger.settings.currency;

        let (income, expense, category_breakdown) = self.ledger.summary(&self.month_filter);
        let balance = income - expense;
        let savings_rate = if income > 0.0 {
            ((income - expense) / income) * 100.0
        } else {
            0.0
        };
        let total_wealth: f64 = self
            .ledger
            .accounts
            .iter()
            .map(|a| self.ledger.account_balance(a.id))
            .sum();
        let (health_score, health_label) = self.ledger.financial_health_score(&self.month_filter);

        // Üst Başlık Çubuğu
        egui::TopBottomPanel::top("top_bar")
            .frame(
                egui::Frame::none()
                    .fill(p.panel_bg)
                    .inner_margin(egui::Margin::symmetric(16.0, 10.0))
                    .stroke(egui::Stroke::new(1.0, p.border)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    draw_app_logo(ui, p.accent, cur.symbol());
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new("Kasa Finans Pro")
                                .size(17.0)
                                .strong()
                                .color(p.text_primary),
                        );
                        ui.label(
                            egui::RichText::new("Kişisel Bütçe, Varlık & Analiz Suite")
                                .small()
                                .color(p.text_muted),
                        );
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let theme_label = if self.ledger.settings.dark_mode {
                            "Açık Tema"
                        } else {
                            "Koyu Tema"
                        };
                        if ui.button(theme_label).clicked() {
                            self.ledger.settings.dark_mode = !self.ledger.settings.dark_mode;
                            self.persist();
                        }
                        if ui.button("Örnek Veri Yükle").clicked() {
                            self.ledger.load_sample_data();
                            self.persist();
                            self.status_msg =
                                "Örnek veriler, hesaplar, hedefler ve borçlar yüklendi."
                                    .to_string();
                        }
                        if !self.month_filter.is_empty() && ui.button("Temizle").clicked() {
                            self.month_filter.clear();
                        }
                        ui.add(
                            egui::TextEdit::singleline(&mut self.month_filter)
                                .desired_width(88.0)
                                .hint_text("YYYY-AA"),
                        );
                        ui.label(egui::RichText::new("Ay:").color(p.text_muted));
                    });
                });
            });

        // Alt Durum Çubuğu
        egui::TopBottomPanel::bottom("status_bar")
            .frame(
                egui::Frame::none()
                    .fill(p.panel_bg)
                    .inner_margin(egui::Margin::symmetric(16.0, 6.0))
                    .stroke(egui::Stroke::new(1.0, p.border)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&self.status_msg).small().color(p.text_muted));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "Toplam Varlık: {}   •   Sağlık: {health_score}/100 ({health_label})   •   {} İşlem",
                                cur.format(total_wealth),
                                self.ledger.transactions.len()
                            ))
                            .small()
                            .strong()
                            .color(p.text_primary),
                        );
                    });
                });
            });

        // Sol Hızlı Ekleme Paneli
        egui::SidePanel::left("left_form")
            .min_width(275.0)
            .max_width(305.0)
            .frame(
                egui::Frame::none()
                    .fill(p.panel_bg)
                    .inner_margin(egui::Margin::same(14.0))
                    .stroke(egui::Stroke::new(1.0, p.border)),
            )
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new("Hızlı İşlem Ekle")
                        .size(15.5)
                        .strong()
                        .color(p.text_primary),
                );
                ui.add_space(4.0);

                card_frame(&p).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.form_kind, TxKind::Expense, "Gider");
                        ui.selectable_value(&mut self.form_kind, TxKind::Income, "Gelir");
                    });
                    ui.add_space(4.0);

                    ui.label(
                        egui::RichText::new(format!("Tutar ({})", cur.symbol()))
                            .small()
                            .color(p.text_muted),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut self.form_amount)
                            .hint_text("Örn: 250.50")
                            .desired_width(f32::INFINITY),
                    );

                    ui.label(egui::RichText::new("Hesap").small().color(p.text_muted));
                    egui::ComboBox::from_id_salt("form_acc")
                        .selected_text(self.ledger.account_name(self.form_account_id))
                        .width(ui.available_width())
                        .show_ui(ui, |ui| {
                            for acc in &self.ledger.accounts {
                                ui.selectable_value(&mut self.form_account_id, acc.id, &acc.name);
                            }
                        });

                    ui.checkbox(&mut self.form_use_custom_cat, "Özel kategori adı");
                    if self.form_use_custom_cat {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.form_custom_category)
                                .hint_text("Örn: Eğitim")
                                .desired_width(f32::INFINITY),
                        );
                    } else {
                        egui::ComboBox::from_id_salt("form_cat")
                            .selected_text(self.form_category.to_string())
                            .width(ui.available_width())
                            .show_ui(ui, |ui| {
                                for cat in Category::presets() {
                                    ui.selectable_value(
                                        &mut self.form_category,
                                        cat.clone(),
                                        cat.to_string(),
                                    );
                                }
                            });
                    }

                    ui.label(egui::RichText::new("Tarih (YYYY-AA-GG)").small().color(p.text_muted));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.form_date)
                            .desired_width(f32::INFINITY),
                    );

                    ui.label(egui::RichText::new("Not").small().color(p.text_muted));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.form_note)
                            .hint_text("Açıklama...")
                            .desired_width(f32::INFINITY),
                    );

                    ui.add_space(6.0);
                    if ui
                        .add_sized(
                            [ui.available_width(), 32.0],
                            primary_button("İşlem Ekle", &p),
                        )
                        .clicked()
                    {
                        self.add_transaction_from_form();
                    }
                });

                let warnings: Vec<_> = category_breakdown
                    .iter()
                    .filter_map(|(cat, spent, lim)| {
                        lim.filter(|l| *spent > *l).map(|l| (cat, *spent, l))
                    })
                    .collect();
                if !warnings.is_empty() {
                    ui.add_space(10.0);
                    card_frame(&p).show(ui, |ui| {
                        draw_badge(ui, "BÜTÇE LİMİTİ AŞIMI", p.expense);
                        ui.add_space(4.0);
                        for (cat, spent, lim) in warnings {
                            ui.label(
                                egui::RichText::new(format!(
                                    "• {cat}: {} / {}",
                                    cur.format_short(spent),
                                    cur.format_short(lim)
                                ))
                                .small()
                                .color(p.expense),
                            );
                        }
                    });
                }
            });

        // Ana İçerik Paneli
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(p.canvas_bg)
                    .inner_margin(egui::Margin::same(16.0)),
            )
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(p.card_bg)
                    .stroke(egui::Stroke::new(1.0, p.border))
                    .rounding(Rounding::same(10.0))
                    .inner_margin(egui::Margin::symmetric(8.0, 6.0))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            nav_pill(ui, &p, &mut self.active_tab, Tab::Dashboard, "Genel Bakış");
                            nav_pill(ui, &p, &mut self.active_tab, Tab::Transactions, "İşlemler");
                            nav_pill(
                                ui,
                                &p,
                                &mut self.active_tab,
                                Tab::AccountsAndGoals,
                                "Hesaplar & Hedefler",
                            );
                            nav_pill(ui, &p, &mut self.active_tab, Tab::Debts, "Borç & Alacak");
                            nav_pill(
                                ui,
                                &p,
                                &mut self.active_tab,
                                Tab::BudgetsAndCalendar,
                                "Bütçe & Takvim",
                            );
                            nav_pill(ui, &p, &mut self.active_tab, Tab::Settings, "Ayarlar");
                        });
                    });

                ui.add_space(12.0);

                match self.active_tab {
                    Tab::Dashboard => {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            ui.columns(4, |cols| {
                                draw_kpi_card(
                                    &mut cols[0],
                                    &p,
                                    "Toplam Gelir",
                                    &cur.format(income),
                                    p.income,
                                    if self.month_filter.is_empty() {
                                        "Tüm zamanlar"
                                    } else {
                                        &self.month_filter
                                    },
                                );
                                draw_kpi_card(
                                    &mut cols[1],
                                    &p,
                                    "Toplam Gider",
                                    &cur.format(expense),
                                    p.expense,
                                    &format!("{} kategori", category_breakdown.len()),
                                );
                                let bal_color = if balance >= 0.0 { p.accent } else { p.expense };
                                draw_kpi_card(
                                    &mut cols[2],
                                    &p,
                                    "Net Akış",
                                    &cur.format(balance),
                                    bal_color,
                                    "Gelir - Gider",
                                );
                                let target_pct = self.ledger.settings.savings_target_pct;
                                let rate_color = if savings_rate >= target_pct {
                                    p.income
                                } else if savings_rate >= 0.0 {
                                    p.warning
                                } else {
                                    p.expense
                                };
                                draw_kpi_card(
                                    &mut cols[3],
                                    &p,
                                    "Tasarruf Oranı",
                                    &format!("%{savings_rate:.1}"),
                                    rate_color,
                                    &format!("Hedef: %{target_pct:.0}+"),
                                );
                            });

                            ui.add_space(12.0);
                            ui.columns(2, |cols| {
                                card_frame(&p).show(&mut cols[0], |ui| {
                                    ui.label(
                                        egui::RichText::new("Kategori Dağılımı")
                                            .size(14.5)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    ui.add_space(8.0);
                                    draw_donut_chart(ui, &p, cur, &category_breakdown);
                                });

                                let series = self.ledger.monthly_series(6);
                                card_frame(&p).show(&mut cols[1], |ui| {
                                    ui.label(
                                        egui::RichText::new("Aylık Gelir / Gider Trendi")
                                            .size(14.5)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    ui.add_space(8.0);
                                    draw_monthly_bar_chart(ui, &p, cur, &series);
                                });
                            });

                            ui.add_space(12.0);
                            ui.columns(2, |cols| {
                                let net_series = self.ledger.cumulative_net_series(8);
                                card_frame(&p).show(&mut cols[0], |ui| {
                                    ui.label(
                                        egui::RichText::new("Kümülatif Net Birikim Trendi")
                                            .size(14.5)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    ui.add_space(6.0);
                                    draw_net_balance_line_chart(ui, &p, cur, &net_series);
                                });

                                card_frame(&p).show(&mut cols[1], |ui| {
                                    let score_color = if health_score >= 80 {
                                        p.income
                                    } else if health_score >= 55 {
                                        p.warning
                                    } else {
                                        p.expense
                                    };
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            egui::RichText::new("Finansal Sağlık & İçgörüler")
                                                .size(14.5)
                                                .strong(),
                                        );
                                        draw_badge(
                                            ui,
                                            &format!("{health_score}/100 • {health_label}"),
                                            score_color,
                                        );
                                    });
                                    ui.add_space(6.0);
                                    ui.add(
                                        egui::ProgressBar::new(health_score as f32 / 100.0)
                                            .fill(score_color),
                                    );
                                    ui.add_space(8.0);

                                    if let Some((top_cat, top_amt, _)) = category_breakdown.first() {
                                        let share = if expense > 0.0 {
                                            (*top_amt / expense) * 100.0
                                        } else {
                                            0.0
                                        };
                                        ui.label(format!(
                                            "• En yüksek gider kalemi: {top_cat} (%{share:.1} pay)"
                                        ));
                                    } else {
                                        ui.label("• Henüz gider analizi için kayıt bulunmuyor.");
                                    }

                                    let pending_debt: f64 = self
                                        .ledger
                                        .debts
                                        .iter()
                                        .filter(|d| d.kind == DebtKind::Payable)
                                        .map(|d| (d.total_amount - d.paid_amount).max(0.0))
                                        .sum();
                                    let pending_rec: f64 = self
                                        .ledger
                                        .debts
                                        .iter()
                                        .filter(|d| d.kind == DebtKind::Receivable)
                                        .map(|d| (d.total_amount - d.paid_amount).max(0.0))
                                        .sum();
                                    ui.label(format!(
                                        "• Kalan Borç: {}   |   Bekleyen Alacak: {}",
                                        cur.format_short(pending_debt),
                                        cur.format_short(pending_rec)
                                    ));
                                    ui.label(format!(
                                        "• Toplam Varlık (Tüm Hesaplar): {}",
                                        cur.format(total_wealth)
                                    ));
                                });
                            });
                        });
                    }
                    Tab::Transactions => {
                        card_frame(&p).show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.search_query)
                                        .desired_width(150.0)
                                        .hint_text("Ara (not veya kategori)..."),
                                );
                                ui.selectable_value(&mut self.kind_filter, KindFilter::All, "Tümü");
                                ui.selectable_value(
                                    &mut self.kind_filter,
                                    KindFilter::Income,
                                    "Gelir",
                                );
                                ui.selectable_value(
                                    &mut self.kind_filter,
                                    KindFilter::Expense,
                                    "Gider",
                                );

                                let cat_text = self
                                    .category_filter
                                    .as_ref()
                                    .map(|c| c.to_string())
                                    .unwrap_or_else(|| "Tüm Kategoriler".to_string());
                                egui::ComboBox::from_id_salt("filter_cat")
                                    .selected_text(cat_text)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut self.category_filter,
                                            None,
                                            "Tüm Kategoriler",
                                        );
                                        for cat in Category::presets() {
                                            ui.selectable_value(
                                                &mut self.category_filter,
                                                Some(cat.clone()),
                                                cat.to_string(),
                                            );
                                        }
                                    });

                                let acc_text = self
                                    .account_filter
                                    .map(|id| self.ledger.account_name(id))
                                    .unwrap_or_else(|| "Tüm Hesaplar".to_string());
                                egui::ComboBox::from_id_salt("filter_acc")
                                    .selected_text(acc_text)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut self.account_filter,
                                            None,
                                            "Tüm Hesaplar",
                                        );
                                        for acc in &self.ledger.accounts {
                                            ui.selectable_value(
                                                &mut self.account_filter,
                                                Some(acc.id),
                                                &acc.name,
                                            );
                                        }
                                    });

                                egui::ComboBox::from_id_salt("sort_mode")
                                    .selected_text(self.sort_mode.label())
                                    .show_ui(ui, |ui| {
                                        for m in [
                                            SortMode::Newest,
                                            SortMode::Oldest,
                                            SortMode::HighestAmount,
                                            SortMode::LowestAmount,
                                        ] {
                                            ui.selectable_value(&mut self.sort_mode, m, m.label());
                                        }
                                    });
                            });
                        });
                        ui.add_space(10.0);

                        let q = self.search_query.trim().to_lowercase();
                        let month = self.month_filter.trim();

                        let mut filtered: Vec<Transaction> = self
                            .ledger
                            .transactions
                            .iter()
                            .filter(|tx| match self.kind_filter {
                                KindFilter::All => true,
                                KindFilter::Income => tx.kind == TxKind::Income,
                                KindFilter::Expense => tx.kind == TxKind::Expense,
                            })
                            .filter(|tx| {
                                self.category_filter
                                    .as_ref()
                                    .map_or(true, |c| &tx.category == c)
                            })
                            .filter(|tx| {
                                self.account_filter
                                    .map_or(true, |aid| tx.account_id == aid)
                            })
                            .filter(|tx| month.is_empty() || tx.date.starts_with(month))
                            .filter(|tx| {
                                q.is_empty()
                                    || tx.note.to_lowercase().contains(&q)
                                    || tx.category.to_string().to_lowercase().contains(&q)
                            })
                            .cloned()
                            .collect();

                        match self.sort_mode {
                            SortMode::Newest => {
                                filtered.sort_by(|a, b| b.date.cmp(&a.date).then(b.id.cmp(&a.id)));
                            }
                            SortMode::Oldest => {
                                filtered.sort_by(|a, b| a.date.cmp(&b.date).then(a.id.cmp(&b.id)));
                            }
                            SortMode::HighestAmount => {
                                filtered.sort_by(|a, b| {
                                    b.amount
                                        .partial_cmp(&a.amount)
                                        .unwrap_or(std::cmp::Ordering::Equal)
                                });
                            }
                            SortMode::LowestAmount => {
                                filtered.sort_by(|a, b| {
                                    a.amount
                                        .partial_cmp(&b.amount)
                                        .unwrap_or(std::cmp::Ordering::Equal)
                                });
                            }
                        }

                        let f_inc: f64 = filtered
                            .iter()
                            .filter(|t| t.kind == TxKind::Income)
                            .map(|t| t.amount)
                            .sum();
                        let f_exp: f64 = filtered
                            .iter()
                            .filter(|t| t.kind == TxKind::Expense)
                            .map(|t| t.amount)
                            .sum();

                        let mut to_delete: Option<u64> = None;
                        let mut to_edit: Option<Transaction> = None;
                        let mut to_duplicate: Option<Transaction> = None;

                        card_frame(&p).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{} kayıt listeleniyor",
                                        filtered.len()
                                    ))
                                    .small()
                                    .color(p.text_muted),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "Net: {}",
                                                cur.format(f_inc - f_exp)
                                            ))
                                            .small()
                                            .strong(),
                                        );
                                        ui.colored_label(
                                            p.expense,
                                            egui::RichText::new(format!(
                                                "Gider: {}",
                                                cur.format(f_exp)
                                            ))
                                            .small(),
                                        );
                                        ui.colored_label(
                                            p.income,
                                            egui::RichText::new(format!(
                                                "Gelir: {}",
                                                cur.format(f_inc)
                                            ))
                                            .small(),
                                        );
                                    },
                                );
                            });
                            ui.separator();

                            if filtered.is_empty() {
                                ui.label(
                                    egui::RichText::new("Filtreye uyan işlem bulunamadı.")
                                        .color(p.text_muted),
                                );
                            } else {
                                egui::ScrollArea::vertical().show(ui, |ui| {
                                    egui::Grid::new("tx_table")
                                        .striped(true)
                                        .spacing([12.0, 8.0])
                                        .num_columns(7)
                                        .show(ui, |ui| {
                                            ui.strong("ID");
                                            ui.strong("Tarih");
                                            ui.strong("Hesap");
                                            ui.strong("Tür");
                                            ui.strong("Tutar");
                                            ui.strong("Kategori");
                                            ui.strong("Not / İşlemler");
                                            ui.end_row();

                                            for tx in &filtered {
                                                ui.label(
                                                    egui::RichText::new(format!("#{}", tx.id))
                                                        .color(p.text_muted),
                                                );
                                                ui.label(&tx.date);
                                                ui.label(self.ledger.account_name(tx.account_id));
                                                let kind_color = match tx.kind {
                                                    TxKind::Income => p.income,
                                                    TxKind::Expense => p.expense,
                                                };
                                                draw_badge(ui, tx.kind.label(), kind_color);
                                                ui.label(
                                                    egui::RichText::new(cur.format(tx.amount))
                                                        .strong(),
                                                );
                                                let [r, g, b] = tx.category.color_rgb();
                                                draw_badge(
                                                    ui,
                                                    &tx.category.to_string(),
                                                    Color32::from_rgb(r, g, b),
                                                );
                                                ui.horizontal(|ui| {
                                                    ui.label(&tx.note);
                                                    if ui.small_button("Düzenle").clicked() {
                                                        to_edit = Some(tx.clone());
                                                    }
                                                    if ui.small_button("Çoğalt").clicked() {
                                                        to_duplicate = Some(tx.clone());
                                                    }
                                                    if ui.small_button("Sil").clicked() {
                                                        to_delete = Some(tx.id);
                                                    }
                                                });
                                                ui.end_row();
                                            }
                                        });
                                });
                            }
                        });

                        if let Some(tx) = to_duplicate {
                            let new_id = self.ledger.add_transaction_in_account(
                                tx.kind,
                                tx.amount,
                                tx.category,
                                today_yyyy_mm_dd(),
                                tx.note,
                                tx.account_id,
                            );
                            self.persist();
                            self.status_msg = format!("İşlem bugünkü tarihle çoğaltıldı (#{new_id}).");
                        }
                        if let Some(tx) = to_edit {
                            self.edit_modal = Some(EditModal {
                                id: tx.id,
                                kind: tx.kind,
                                amount: format!("{:.2}", tx.amount),
                                category: tx.category,
                                date: tx.date,
                                note: tx.note,
                                account_id: tx.account_id,
                            });
                        }
                        if let Some(id) = to_delete {
                            if self.ledger.delete_transaction(id) {
                                self.persist();
                                self.status_msg = format!("#{id} numaralı işlem silindi.");
                            }
                        }
                    }
                    Tab::AccountsAndGoals => {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            ui.columns(2, |cols| {
                                card_frame(&p).show(&mut cols[0], |ui| {
                                    ui.label(
                                        egui::RichText::new("Hesaplar ve Cüzdanlar")
                                            .size(15.5)
                                            .strong(),
                                    );
                                    ui.add_space(6.0);

                                    for acc in &self.ledger.accounts {
                                        let bal = self.ledger.account_balance(acc.id);
                                        let c = if bal >= 0.0 { p.income } else { p.expense };
                                        ui.horizontal(|ui| {
                                            ui.strong(&acc.name);
                                            draw_badge(ui, acc.kind.label(), p.accent);
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    ui.colored_label(
                                                        c,
                                                        egui::RichText::new(cur.format(bal))
                                                            .strong(),
                                                    );
                                                },
                                            );
                                        });
                                    }

                                    ui.add_space(10.0);
                                    ui.separator();
                                    ui.strong("Yeni Hesap Ekle");
                                    ui.horizontal_wrapped(|ui| {
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.acc_name)
                                                .desired_width(110.0)
                                                .hint_text("Hesap adı"),
                                        );
                                        egui::ComboBox::from_id_salt("new_acc_kind")
                                            .selected_text(self.acc_kind.label())
                                            .show_ui(ui, |ui| {
                                                for k in [
                                                    AccountKind::Cash,
                                                    AccountKind::Bank,
                                                    AccountKind::CreditCard,
                                                ] {
                                                    ui.selectable_value(
                                                        &mut self.acc_kind,
                                                        k,
                                                        k.label(),
                                                    );
                                                }
                                            });
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.acc_initial)
                                                .desired_width(70.0)
                                                .hint_text("Açılış"),
                                        );
                                        if ui.add(primary_button("Ekle", &p)).clicked()
                                            && !self.acc_name.trim().is_empty()
                                        {
                                            let init = self
                                                .acc_initial
                                                .trim()
                                                .replace(',', ".")
                                                .parse::<f64>()
                                                .unwrap_or(0.0);
                                            let id = self.ledger.add_account(
                                                self.acc_name.trim().to_string(),
                                                self.acc_kind,
                                                init,
                                            );
                                            self.persist();
                                            self.acc_name.clear();
                                            self.status_msg = format!("Yeni hesap eklendi (#{id}).");
                                        }
                                    });

                                    ui.add_space(10.0);
                                    ui.separator();
                                    ui.strong("Hesaplar Arası Transfer");
                                    ui.horizontal_wrapped(|ui| {
                                        egui::ComboBox::from_id_salt("tr_from")
                                            .selected_text(
                                                self.ledger.account_name(self.transfer_from),
                                            )
                                            .show_ui(ui, |ui| {
                                                for acc in &self.ledger.accounts {
                                                    ui.selectable_value(
                                                        &mut self.transfer_from,
                                                        acc.id,
                                                        &acc.name,
                                                    );
                                                }
                                            });
                                        ui.label("->");
                                        egui::ComboBox::from_id_salt("tr_to")
                                            .selected_text(
                                                self.ledger.account_name(self.transfer_to),
                                            )
                                            .show_ui(ui, |ui| {
                                                for acc in &self.ledger.accounts {
                                                    ui.selectable_value(
                                                        &mut self.transfer_to,
                                                        acc.id,
                                                        &acc.name,
                                                    );
                                                }
                                            });
                                    });
                                    ui.horizontal(|ui| {
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.transfer_amount)
                                                .desired_width(80.0)
                                                .hint_text("Tutar"),
                                        );
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.transfer_note)
                                                .desired_width(120.0)
                                                .hint_text("Not"),
                                        );
                                        if ui.add(primary_button("Transfer Yap", &p)).clicked() {
                                            if self.transfer_from == self.transfer_to {
                                                self.status_msg =
                                                    "Kaynak ve hedef hesap farklı olmalı."
                                                        .to_string();
                                            } else if let Ok(amt) = self
                                                .transfer_amount
                                                .trim()
                                                .replace(',', ".")
                                                .parse::<f64>()
                                            {
                                                if amt > 0.0 && amt.is_finite() {
                                                    self.ledger.transfer(
                                                        self.transfer_from,
                                                        self.transfer_to,
                                                        amt,
                                                        today_yyyy_mm_dd(),
                                                        self.transfer_note.trim().to_string(),
                                                    );
                                                    self.persist();
                                                    self.transfer_amount.clear();
                                                    self.transfer_note.clear();
                                                    self.status_msg = format!(
                                                        "{} transfer edildi.",
                                                        cur.format(amt)
                                                    );
                                                }
                                            }
                                        }
                                    });
                                });

                                card_frame(&p).show(&mut cols[1], |ui| {
                                    ui.label(
                                        egui::RichText::new("Birikim Hedefleri (Kumbara)")
                                            .size(15.5)
                                            .strong(),
                                    );
                                    ui.add_space(6.0);

                                    ui.horizontal_wrapped(|ui| {
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.goal_name)
                                                .desired_width(115.0)
                                                .hint_text("Hedef adı"),
                                        );
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.goal_target)
                                                .desired_width(80.0)
                                                .hint_text("Hedef"),
                                        );
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.goal_deadline)
                                                .desired_width(85.0)
                                                .hint_text("YYYY-AA-GG"),
                                        );
                                        if ui.add(primary_button("Hedef Ekle", &p)).clicked()
                                            && !self.goal_name.trim().is_empty()
                                        {
                                            if let Ok(target) = self
                                                .goal_target
                                                .trim()
                                                .replace(',', ".")
                                                .parse::<f64>()
                                            {
                                                if target > 0.0 {
                                                    let id = self.ledger.add_goal(
                                                        self.goal_name.trim().to_string(),
                                                        target,
                                                        self.goal_deadline.trim().to_string(),
                                                    );
                                                    self.persist();
                                                    self.goal_name.clear();
                                                    self.goal_target.clear();
                                                    self.status_msg =
                                                        format!("Birikim hedefi eklendi (#{id}).");
                                                }
                                            }
                                        }
                                    });

                                    ui.add_space(10.0);
                                    let mut del_goal: Option<u64> = None;
                                    let mut add_contrib: Option<(u64, f64)> = None;

                                    if self.ledger.goals.is_empty() {
                                        ui.label(
                                            egui::RichText::new("Henüz birikim hedefi eklenmedi.")
                                                .color(p.text_muted),
                                        );
                                    } else {
                                        for g in &self.ledger.goals {
                                            let ratio = if g.target_amount > 0.0 {
                                                (g.saved_amount / g.target_amount).min(1.0) as f32
                                            } else {
                                                0.0
                                            };
                                            let remaining =
                                                (g.target_amount - g.saved_amount).max(0.0);

                                            ui.horizontal(|ui| {
                                                ui.strong(&g.name);
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "{} / {} • {}",
                                                        cur.format_short(g.saved_amount),
                                                        cur.format_short(g.target_amount),
                                                        g.deadline
                                                    ))
                                                    .small()
                                                    .color(p.text_muted),
                                                );
                                                if ui.small_button("Sil").clicked() {
                                                    del_goal = Some(g.id);
                                                }
                                            });
                                            ui.add(
                                                egui::ProgressBar::new(ratio)
                                                    .fill(p.income)
                                                    .show_percentage()
                                                    .text(format!(
                                                        "Kalan: {}",
                                                        cur.format_short(remaining)
                                                    )),
                                            );
                                            let entry = self
                                                .goal_contrib_inputs
                                                .entry(g.id)
                                                .or_default();
                                            ui.horizontal(|ui| {
                                                ui.add(
                                                    egui::TextEdit::singleline(entry)
                                                        .desired_width(80.0)
                                                        .hint_text("+ Tutar"),
                                                );
                                                if ui.small_button("Katkı Ekle").clicked() {
                                                    if let Ok(val) = entry
                                                        .trim()
                                                        .replace(',', ".")
                                                        .parse::<f64>()
                                                    {
                                                        if val > 0.0 {
                                                            add_contrib = Some((g.id, val));
                                                            entry.clear();
                                                        }
                                                    }
                                                }
                                            });
                                            ui.add_space(8.0);
                                        }
                                    }

                                    if let Some((gid, amt)) = add_contrib {
                                        self.ledger.contribute_goal(gid, amt);
                                        self.persist();
                                        self.status_msg =
                                            format!("Hedefe {} eklendi.", cur.format(amt));
                                    }
                                    if let Some(gid) = del_goal {
                                        self.ledger.delete_goal(gid);
                                        self.persist();
                                        self.status_msg = format!("#{gid} numaralı hedef silindi.");
                                    }
                                });
                            });
                        });
                    }
                    Tab::Debts => {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            card_frame(&p).show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new("Yeni Borç / Alacak Kaydı")
                                        .size(15.5)
                                        .strong(),
                                );
                                ui.add_space(6.0);
                                ui.horizontal_wrapped(|ui| {
                                    ui.selectable_value(
                                        &mut self.debt_kind,
                                        DebtKind::Payable,
                                        "Borç (Ödeyeceğim)",
                                    );
                                    ui.selectable_value(
                                        &mut self.debt_kind,
                                        DebtKind::Receivable,
                                        "Alacak (Tahsil Edeceğim)",
                                    );
                                });
                                ui.horizontal_wrapped(|ui| {
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.debt_counterparty)
                                            .desired_width(140.0)
                                            .hint_text("Kişi / Kurum"),
                                    );
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.debt_amount)
                                            .desired_width(90.0)
                                            .hint_text("Toplam Tutar"),
                                    );
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.debt_due)
                                            .desired_width(90.0)
                                            .hint_text("Vade YYYY-AA-GG"),
                                    );
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.debt_note)
                                            .desired_width(140.0)
                                            .hint_text("Açıklama"),
                                    );
                                    if ui.add(primary_button("Kaydet", &p)).clicked()
                                        && !self.debt_counterparty.trim().is_empty()
                                    {
                                        if let Ok(amt) = self
                                            .debt_amount
                                            .trim()
                                            .replace(',', ".")
                                            .parse::<f64>()
                                        {
                                            if amt > 0.0 {
                                                let id = self.ledger.add_debt(
                                                    self.debt_counterparty.trim().to_string(),
                                                    self.debt_kind,
                                                    amt,
                                                    self.debt_due.trim().to_string(),
                                                    self.debt_note.trim().to_string(),
                                                );
                                                self.persist();
                                                self.debt_counterparty.clear();
                                                self.debt_amount.clear();
                                                self.debt_note.clear();
                                                self.status_msg =
                                                    format!("Borç/Alacak kaydı eklendi (#{id}).");
                                            }
                                        }
                                    }
                                });
                            });

                            ui.add_space(10.0);
                            let mut pay_action: Option<(u64, f64)> = None;
                            let mut del_debt: Option<u64> = None;

                            card_frame(&p).show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new("Aktif Borç ve Alacaklar")
                                        .size(15.5)
                                        .strong(),
                                );
                                ui.add_space(6.0);

                                if self.ledger.debts.is_empty() {
                                    ui.label(
                                        egui::RichText::new("Kayıtlı borç veya alacak bulunmuyor.")
                                            .color(p.text_muted),
                                    );
                                } else {
                                    for d in &self.ledger.debts {
                                        let ratio = if d.total_amount > 0.0 {
                                            (d.paid_amount / d.total_amount).min(1.0) as f32
                                        } else {
                                            0.0
                                        };
                                        let remaining = (d.total_amount - d.paid_amount).max(0.0);
                                        let badge_color = match d.kind {
                                            DebtKind::Payable => p.expense,
                                            DebtKind::Receivable => p.income,
                                        };
                                        ui.horizontal(|ui| {
                                            draw_badge(ui, d.kind.label(), badge_color);
                                            ui.strong(&d.counterparty);
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "Vade: {} • {}",
                                                    d.due_date, d.note
                                                ))
                                                .small()
                                                .color(p.text_muted),
                                            );
                                            if ui.small_button("Sil").clicked() {
                                                del_debt = Some(d.id);
                                            }
                                        });
                                        ui.add(
                                            egui::ProgressBar::new(ratio)
                                                .fill(badge_color)
                                                .show_percentage()
                                                .text(format!(
                                                    "Ödenen: {} / {} (Kalan: {})",
                                                    cur.format_short(d.paid_amount),
                                                    cur.format_short(d.total_amount),
                                                    cur.format_short(remaining)
                                                )),
                                        );
                                        let entry = self.debt_pay_inputs.entry(d.id).or_default();
                                        ui.horizontal(|ui| {
                                            ui.add(
                                                egui::TextEdit::singleline(entry)
                                                    .desired_width(90.0)
                                                    .hint_text("Ödeme tutarı"),
                                            );
                                            if ui.small_button("Ödeme İşle").clicked() {
                                                if let Ok(v) =
                                                    entry.trim().replace(',', ".").parse::<f64>()
                                                {
                                                    if v > 0.0 {
                                                        pay_action = Some((d.id, v));
                                                        entry.clear();
                                                    }
                                                }
                                            }
                                        });
                                        ui.add_space(8.0);
                                    }
                                }
                            });

                            if let Some((did, amt)) = pay_action {
                                self.ledger.pay_debt(did, amt);
                                self.persist();
                                self.status_msg = format!("{} ödeme işlendi.", cur.format(amt));
                            }
                            if let Some(did) = del_debt {
                                self.ledger.delete_debt(did);
                                self.persist();
                                self.status_msg = format!("#{did} numaralı borç/alacak silindi.");
                            }
                        });
                    }
                    Tab::BudgetsAndCalendar => {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            ui.columns(2, |cols| {
                                card_frame(&p).show(&mut cols[0], |ui| {
                                    ui.label(
                                        egui::RichText::new("Aylık Bütçe Limitleri")
                                            .size(15.5)
                                            .strong(),
                                    );
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        egui::ComboBox::from_id_salt("budget_cat")
                                            .selected_text(self.budget_category.to_string())
                                            .show_ui(ui, |ui| {
                                                for cat in Category::presets() {
                                                    ui.selectable_value(
                                                        &mut self.budget_category,
                                                        cat.clone(),
                                                        cat.to_string(),
                                                    );
                                                }
                                            });
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.budget_amount)
                                                .desired_width(90.0)
                                                .hint_text("Limit"),
                                        );
                                        if ui.add(primary_button("Kaydet", &p)).clicked() {
                                            self.update_budget_from_form();
                                        }
                                    });
                                    ui.add_space(10.0);

                                    let mut del_budget: Option<Category> = None;
                                    if self.ledger.budgets.is_empty() {
                                        ui.label(
                                            egui::RichText::new("Henüz bütçe limiti tanımlanmadı.")
                                                .color(p.text_muted),
                                        );
                                    } else {
                                        for b in &self.ledger.budgets {
                                            let spent = category_breakdown
                                                .iter()
                                                .find(|(c, _, _)| c == &b.category)
                                                .map(|(_, s, _)| *s)
                                                .unwrap_or(0.0);
                                            let ratio = if b.monthly_limit > 0.0 {
                                                (spent / b.monthly_limit).min(1.0) as f32
                                            } else {
                                                0.0
                                            };
                                            let bar_fill = if spent > b.monthly_limit {
                                                p.expense
                                            } else if ratio > 0.8 {
                                                p.warning
                                            } else {
                                                p.accent
                                            };

                                            ui.horizontal(|ui| {
                                                ui.strong(format!("{}:", b.category));
                                                ui.label(format!(
                                                    "{} / {}",
                                                    cur.format_short(spent),
                                                    cur.format_short(b.monthly_limit)
                                                ));
                                                if spent > b.monthly_limit {
                                                    draw_badge(ui, "AŞILDI", p.expense);
                                                }
                                                if ui.small_button("Kaldır").clicked() {
                                                    del_budget = Some(b.category.clone());
                                                }
                                            });
                                            ui.add(
                                                egui::ProgressBar::new(ratio)
                                                    .fill(bar_fill)
                                                    .show_percentage(),
                                            );
                                            ui.add_space(6.0);
                                        }
                                    }
                                    if let Some(cat) = del_budget {
                                        self.ledger.delete_budget(&cat);
                                        self.persist();
                                        self.status_msg = format!("{cat} bütçe limiti kaldırıldı.");
                                    }
                                });

                                let current_month = current_yyyy_mm();
                                card_frame(&p).show(&mut cols[1], |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            egui::RichText::new("Ödeme Takvimi & Kurallar")
                                                .size(15.5)
                                                .strong(),
                                        );
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if ui.add(primary_button("Bu Aya Uygula", &p)).clicked() {
                                                    let count = self
                                                        .ledger
                                                        .apply_recurring_for_month(&current_month);
                                                    self.persist();
                                                    self.status_msg = if count == 0 {
                                                        format!(
                                                            "{current_month} için bekleyen kural yok."
                                                        )
                                                    } else {
                                                        format!(
                                                            "{current_month} için {count} işlem eklendi."
                                                        )
                                                    };
                                                }
                                            },
                                        );
                                    });
                                    ui.add_space(6.0);

                                    ui.horizontal(|ui| {
                                        ui.selectable_value(
                                            &mut self.rec_kind,
                                            TxKind::Expense,
                                            "Gider",
                                        );
                                        ui.selectable_value(
                                            &mut self.rec_kind,
                                            TxKind::Income,
                                            "Gelir",
                                        );
                                        egui::ComboBox::from_id_salt("rec_acc")
                                            .selected_text(self.ledger.account_name(self.rec_account_id))
                                            .show_ui(ui, |ui| {
                                                for acc in &self.ledger.accounts {
                                                    ui.selectable_value(
                                                        &mut self.rec_account_id,
                                                        acc.id,
                                                        &acc.name,
                                                    );
                                                }
                                            });
                                    });
                                    ui.horizontal_wrapped(|ui| {
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.rec_amount)
                                                .desired_width(75.0)
                                                .hint_text("Tutar"),
                                        );
                                        egui::ComboBox::from_id_salt("rec_cat")
                                            .selected_text(self.rec_category.to_string())
                                            .show_ui(ui, |ui| {
                                                for cat in Category::presets() {
                                                    ui.selectable_value(
                                                        &mut self.rec_category,
                                                        cat.clone(),
                                                        cat.to_string(),
                                                    );
                                                }
                                            });
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.rec_day)
                                                .desired_width(35.0)
                                                .hint_text("Gün"),
                                        );
                                    });
                                    ui.horizontal(|ui| {
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.rec_note)
                                                .desired_width(160.0)
                                                .hint_text("Açıklama (ör. Kira)"),
                                        );
                                        if ui.add(primary_button("Kural Ekle", &p)).clicked() {
                                            self.add_recurring_from_form();
                                        }
                                    });

                                    ui.add_space(10.0);
                                    let mut rules_sorted = self.ledger.recurring_rules.clone();
                                    rules_sorted.sort_by_key(|r| r.day_of_month);

                                    let pending_exp: f64 = rules_sorted
                                        .iter()
                                        .filter(|r| {
                                            r.kind == TxKind::Expense
                                                && r.last_applied_month.as_deref()
                                                    != Some(&current_month)
                                        })
                                        .map(|r| r.amount)
                                        .sum();

                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{current_month} bekleyen sabit gider: {}",
                                            cur.format(pending_exp)
                                        ))
                                        .small()
                                        .color(p.text_muted),
                                    );
                                    ui.add_space(4.0);

                                    let mut del_rec: Option<u64> = None;
                                    for r in &rules_sorted {
                                        let applied = r.last_applied_month.as_deref()
                                            == Some(&current_month);
                                        ui.horizontal(|ui| {
                                            draw_badge(
                                                ui,
                                                if applied { "İşlendi" } else { "Bekliyor" },
                                                if applied { p.income } else { p.warning },
                                            );
                                            ui.label(format!(
                                                "Ayın {}. günü • {} • {} • {}",
                                                r.day_of_month,
                                                r.kind.label(),
                                                cur.format_short(r.amount),
                                                r.note
                                            ));
                                            if ui.small_button("Sil").clicked() {
                                                del_rec = Some(r.id);
                                            }
                                        });
                                    }
                                    if let Some(id) = del_rec {
                                        if self.ledger.delete_recurring(id) {
                                            self.persist();
                                            self.status_msg =
                                                format!("#{id} numaralı kural silindi.");
                                        }
                                    }
                                });
                            });
                        });
                    }
                    Tab::Settings => {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            ui.columns(2, |cols| {
                                card_frame(&p).show(&mut cols[0], |ui| {
                                    ui.label(
                                        egui::RichText::new("Görünüm & Uygulama Ayarları")
                                            .size(15.5)
                                            .strong(),
                                    );
                                    ui.add_space(8.0);

                                    let mut changed = false;

                                    ui.horizontal(|ui| {
                                        ui.label("Tema:");
                                        changed |= ui
                                            .selectable_value(
                                                &mut self.ledger.settings.dark_mode,
                                                true,
                                                "Koyu (Midnight)",
                                            )
                                            .changed();
                                        changed |= ui
                                            .selectable_value(
                                                &mut self.ledger.settings.dark_mode,
                                                false,
                                                "Açık (Porcelain)",
                                            )
                                            .changed();
                                    });

                                    ui.horizontal(|ui| {
                                        ui.label("Vurgu Rengi:");
                                        egui::ComboBox::from_id_salt("set_accent")
                                            .selected_text(self.ledger.settings.accent.label())
                                            .show_ui(ui, |ui| {
                                                for ac in [
                                                    AccentChoice::Blue,
                                                    AccentChoice::Emerald,
                                                    AccentChoice::Violet,
                                                    AccentChoice::Amber,
                                                ] {
                                                    if ui
                                                        .selectable_value(
                                                            &mut self.ledger.settings.accent,
                                                            ac,
                                                            ac.label(),
                                                        )
                                                        .changed()
                                                    {
                                                        changed = true;
                                                    }
                                                }
                                            });
                                    });

                                    ui.horizontal(|ui| {
                                        ui.label("Para Birimi:");
                                        for c_opt in [
                                            Currency::Try,
                                            Currency::Usd,
                                            Currency::Eur,
                                            Currency::Gbp,
                                        ] {
                                            changed |= ui
                                                .selectable_value(
                                                    &mut self.ledger.settings.currency,
                                                    c_opt,
                                                    c_opt.code(),
                                                )
                                                .changed();
                                        }
                                    });

                                    ui.horizontal(|ui| {
                                        ui.label("Tasarruf Hedefi (%):");
                                        changed |= ui
                                            .add(egui::Slider::new(
                                                &mut self.ledger.settings.savings_target_pct,
                                                5.0..=60.0,
                                            ))
                                            .changed();
                                    });

                                    ui.horizontal(|ui| {
                                        ui.label("Arayüz Ölçeği:");
                                        changed |= ui
                                            .add(egui::Slider::new(
                                                &mut self.ledger.settings.ui_scale,
                                                0.9..=1.25,
                                            ))
                                            .changed();
                                    });

                                    changed |= ui
                                        .checkbox(
                                            &mut self.ledger.settings.auto_apply_recurring,
                                            "Açılışta bu ayın tekrarlayan kurallarını otomatik uygula",
                                        )
                                        .changed();

                                    if changed {
                                        self.persist();
                                        self.status_msg = "Ayarlar kaydedildi.".to_string();
                                    }
                                });

                                card_frame(&p).show(&mut cols[1], |ui| {
                                    ui.label(
                                        egui::RichText::new("Veri Yönetimi, Yedek & CSV")
                                            .size(15.5)
                                            .strong(),
                                    );
                                    ui.add_space(4.0);
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "Veri Dosyası: {}",
                                            self.data_path.display()
                                        ))
                                        .small()
                                        .color(p.text_muted),
                                    );
                                    ui.add_space(8.0);

                                    ui.strong("Banka Ekstresi (CSV) İçe Aktarma");
                                    ui.horizontal_wrapped(|ui| {
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.import_csv_path)
                                                .desired_width(180.0),
                                        );
                                        if ui.add(primary_button("CSV İçe Aktar", &p)).clicked() {
                                            let path = PathBuf::from(self.import_csv_path.trim());
                                            match import_csv(
                                                &path,
                                                &mut self.ledger,
                                                self.form_account_id,
                                            ) {
                                                Ok(n) => {
                                                    self.persist();
                                                    self.status_msg =
                                                        format!("{n} işlem CSV'den içe aktarıldı.");
                                                }
                                                Err(e) => self.status_msg = e,
                                            }
                                        }
                                        if ui.button("Örnek Banka CSV Oluştur").clicked() {
                                            let path = PathBuf::from(self.import_csv_path.trim());
                                            match create_sample_bank_csv(&path) {
                                                Ok(()) => {
                                                    self.status_msg = format!(
                                                        "'{}' oluşturuldu.",
                                                        path.display()
                                                    );
                                                }
                                                Err(e) => self.status_msg = e,
                                            }
                                        }
                                    });

                                    ui.add_space(10.0);
                                    ui.horizontal_wrapped(|ui| {
                                        if ui.button("CSV Dışa Aktar (rapor.csv)").clicked() {
                                            let out = PathBuf::from("rapor.csv");
                                            match export_csv(&out, &self.ledger) {
                                                Ok(()) => {
                                                    self.status_msg = format!(
                                                        "{} işlem 'rapor.csv' dosyasına aktarıldı.",
                                                        self.ledger.transactions.len()
                                                    );
                                                }
                                                Err(e) => self.status_msg = e,
                                            }
                                        }
                                        if ui.button("Tarihli Yedek Al").clicked() {
                                            match create_backup(
                                                &self.data_path,
                                                &self.ledger,
                                                &today_yyyy_mm_dd(),
                                            ) {
                                                Ok(bp) => {
                                                    self.status_msg = format!(
                                                        "Yedek alındı: {}",
                                                        bp.display()
                                                    );
                                                }
                                                Err(e) => self.status_msg = e,
                                            }
                                        }
                                    });

                                    ui.add_space(14.0);
                                    ui.separator();
                                    draw_badge(ui, "TEHLİKELİ BÖLGE", p.expense);
                                    ui.checkbox(
                                        &mut self.confirm_reset,
                                        "Tüm işlemleri, hesapları, hedefleri ve borçları sil",
                                    );
                                    if ui
                                        .add_enabled(
                                            self.confirm_reset,
                                            egui::Button::new("Tüm Veriyi Sıfırla"),
                                        )
                                        .clicked()
                                    {
                                        self.ledger = Ledger::default();
                                        self.persist();
                                        self.confirm_reset = false;
                                        self.status_msg = "Tüm veriler sıfırlandı.".to_string();
                                    }
                                });
                            });
                        });
                    }
                }
            });

        // İşlem Düzenleme Penceresi (Modal)
        if let Some(mut modal) = self.edit_modal.take() {
            let mut keep_open = true;
            let mut save_clicked = false;
            egui::Window::new(format!("İşlemi Düzenle (#{})", modal.id))
                .collapsible(false)
                .resizable(false)
                .open(&mut keep_open)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut modal.kind, TxKind::Expense, "Gider");
                        ui.selectable_value(&mut modal.kind, TxKind::Income, "Gelir");
                    });
                    egui::ComboBox::from_id_salt("edit_acc")
                        .selected_text(self.ledger.account_name(modal.account_id))
                        .show_ui(ui, |ui| {
                            for acc in &self.ledger.accounts {
                                ui.selectable_value(&mut modal.account_id, acc.id, &acc.name);
                            }
                        });
                    ui.horizontal(|ui| {
                        ui.label("Tutar:");
                        ui.text_edit_singleline(&mut modal.amount);
                    });
                    egui::ComboBox::from_id_salt("edit_cat")
                        .selected_text(modal.category.to_string())
                        .show_ui(ui, |ui| {
                            for cat in Category::presets() {
                                ui.selectable_value(
                                    &mut modal.category,
                                    cat.clone(),
                                    cat.to_string(),
                                );
                            }
                        });
                    ui.horizontal(|ui| {
                        ui.label("Tarih:");
                        ui.text_edit_singleline(&mut modal.date);
                    });
                    ui.horizontal(|ui| {
                        ui.label("Not:");
                        ui.text_edit_singleline(&mut modal.note);
                    });
                    ui.add_space(8.0);
                    if ui.add(primary_button("Değişiklikleri Kaydet", &p)).clicked() {
                        save_clicked = true;
                    }
                });

            if save_clicked {
                if let Ok(amount) = modal.amount.trim().replace(',', ".").parse::<f64>() {
                    if amount > 0.0 && amount.is_finite() && is_valid_date(modal.date.trim()) {
                        self.ledger.update_transaction(
                            modal.id,
                            modal.kind,
                            amount,
                            modal.category,
                            modal.date.trim().to_string(),
                            modal.note.trim().to_string(),
                            modal.account_id,
                        );
                        self.persist();
                        self.status_msg = format!("#{} numaralı işlem güncellendi.", modal.id);
                    } else {
                        self.status_msg = "Geçersiz tutar veya tarih (YYYY-AA-GG).".to_string();
                        self.edit_modal = Some(modal);
                    }
                } else {
                    self.status_msg = "Geçersiz tutar.".to_string();
                    self.edit_modal = Some(modal);
                }
            } else if keep_open {
                self.edit_modal = Some(modal);
            }
        }
    }
}

fn today_yyyy_mm_dd() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let z = (secs / 86_400) + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    format!("{year:04}-{m:02}-{d:02}")
}

fn current_yyyy_mm() -> String {
    today_yyyy_mm_dd()[0..7].to_string()
}

fn is_valid_date(s: &str) -> bool {
    let bytes = s.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let Ok(year) = s[0..4].parse::<u32>() else {
        return false;
    };
    let Ok(month) = s[5..7].parse::<u32>() else {
        return false;
    };
    let Ok(day) = s[8..10].parse::<u32>() else {
        return false;
    };
    year >= 1900 && (1..=12).contains(&month) && (1..=31).contains(&day)
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1220.0, 760.0])
            .with_min_inner_size([900.0, 600.0]),
        ..Default::default()
    };

    let data_path = resolve_data_path();
    eframe::run_native(
        "Kasa Finans Pro",
        options,
        Box::new(move |_cc| Ok(Box::new(KasaApp::new(data_path)))),
    )
}
