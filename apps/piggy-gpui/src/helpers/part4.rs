use crate::*;
use gpui::relative;

pub(crate) fn pomodoro_break_seconds_with(override_seconds: Option<u64>) -> u64 {
    override_seconds
        .filter(|seconds| *seconds > 0)
        .unwrap_or(u64::from(POMODORO_BREAK_MINUTES) * 60)
}

pub(crate) fn rarity_label(rarity: &str) -> &'static str {
    match rarity {
        "common" => "普通",
        "uncommon" => "少见",
        "rare" => "稀有",
        "legend" => "传说",
        _ => "未知",
    }
}

pub(crate) fn dex_section_tile(section: DexSection, got: usize, total: usize) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(3.))
        .min_w_0()
        .cursor_pointer()
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(56.))
                .rounded(px(15.))
                .bg(rgb(section.color().hex()))
                .shadow(vec![theme::tile_shadow(3.)])
                .child(
                    div()
                        .text_size(px(26.))
                        .line_height(px(28.))
                        .child(section.emoji()),
                ),
        )
        .child(
            div()
                .w_full()
                .truncate()
                .text_center()
                .text_size(px(10.5))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT))
                .child(section.label()),
        )
        .child(
            div()
                .text_size(px(9.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme::TEXT_2))
                .child(if total == 0 {
                    "等待收录".to_string()
                } else {
                    format!("{got}/{total}")
                }),
        )
        .child(
            div()
                .w(px(52.))
                .h(px(5.))
                .rounded(px(3.))
                .bg(rgb(theme::BG_DISABLED))
                .overflow_hidden()
                .child(
                    div()
                        .h_full()
                        .w(relative(if total == 0 {
                            0.
                        } else {
                            (got as f32 / total as f32).clamp(0., 1.)
                        }))
                        .rounded(px(3.))
                        .bg(rgb(section.color().hex())),
                ),
        )
}

pub(crate) fn dex_entry_tile(entry: &DexEntry, acquired: Option<i64>, section: DexSection) -> Div {
    let unlocked = acquired.is_some();
    let mut square = div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .size(px(56.))
        .rounded(px(15.))
        .bg(rgb(section.color().hex()))
        .shadow(vec![theme::tile_shadow(3.)]);
    if !unlocked {
        square = square.opacity(0.35);
    }
    square = square.child(
        div()
            .text_size(px(26.))
            .line_height(px(28.))
            .child(entry.emoji),
    );
    if let Some(count) = acquired
        && count > 1
    {
        square = square.child(
            div()
                .absolute()
                .top(px(-5.))
                .right(px(-6.))
                .px(px(5.))
                .py(px(2.))
                .rounded(px(8.))
                .bg(rgb(theme::PRIMARY))
                .text_size(px(9.))
                .font_weight(FontWeight::BOLD)
                .text_color(gpui::white())
                .child(format!("×{count}")),
        );
    }
    if !unlocked {
        square = square.child(
            div()
                .absolute()
                .top(px(-5.))
                .left(px(-4.))
                .px(px(4.))
                .py(px(2.))
                .rounded(px(8.))
                .bg(rgb(theme::BG_CONTENT))
                .text_size(px(9.))
                .child("🔒"),
        );
    }
    let label = if unlocked {
        entry.label.to_string()
    } else {
        format!("未知{}", section.label())
    };
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(4.))
        .min_w_0()
        .child(square)
        .child(
            div()
                .w_full()
                .truncate()
                .text_center()
                .text_size(px(10.5))
                .font_weight(FontWeight::BOLD)
                .text_color(if unlocked {
                    rgb(theme::TEXT)
                } else {
                    rgb(theme::TEXT_2)
                })
                .child(label),
        )
}

pub(crate) fn dex_live_entry_tile(
    emoji: &str,
    label: &str,
    count: i64,
    section: DexSection,
) -> Div {
    let mut square = div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .size(px(56.))
        .rounded(px(15.))
        .bg(rgb(section.color().hex()))
        .shadow(vec![theme::tile_shadow(3.)])
        .child(
            div()
                .text_size(px(26.))
                .line_height(px(28.))
                .child(emoji.to_string()),
        );
    if count > 1 {
        square = square.child(
            div()
                .absolute()
                .top(px(-5.))
                .right(px(-6.))
                .px(px(5.))
                .py(px(2.))
                .rounded(px(8.))
                .bg(rgb(theme::PRIMARY))
                .text_size(px(9.))
                .font_weight(FontWeight::BOLD)
                .text_color(gpui::white())
                .child(format!("×{count}")),
        );
    }
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(4.))
        .min_w_0()
        .child(square)
        .child(
            div()
                .w_full()
                .truncate()
                .text_center()
                .text_size(px(10.5))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT))
                .child(label.to_string()),
        )
}

pub(crate) fn shop_item_tile(
    item: &'static piggy_core::items::Item,
    owned: i64,
    color: TileColor,
    note: &str,
    needed: bool,
) -> Div {
    let mut badge = div()
        .absolute()
        .top(px(-5.))
        .right(px(-6.))
        .px(px(5.))
        .py(px(2.))
        .rounded(px(8.))
        .bg(rgb(theme::PRIMARY))
        .text_size(px(9.))
        .font_weight(FontWeight::BOLD)
        .text_color(gpui::white());
    if owned > 0 {
        badge = badge.child(format!("×{owned}"));
    } else {
        badge = badge.opacity(0.);
    }

    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(3.))
        .min_w_0()
        .cursor_pointer()
        .child(
            div()
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .size(px(56.))
                .rounded(px(15.))
                .bg(rgb(color.hex()))
                .shadow(vec![theme::tile_shadow(3.)])
                .hover(|style| style.shadow(vec![theme::tile_shadow(5.)]))
                .child(
                    div()
                        .text_size(px(26.))
                        .line_height(px(28.))
                        .child(item.emoji),
                )
                .child(badge),
        )
        .child(
            div()
                .w_full()
                .truncate()
                .text_center()
                .text_size(px(10.5))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT))
                .child(item.label),
        )
        .child(
            div()
                .text_size(px(9.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(if needed {
                    rgb(theme::PRIMARY)
                } else {
                    rgb(theme::TEXT_2)
                })
                .child(if needed {
                    format!("需要 · {note}")
                } else {
                    note.to_string()
                }),
        )
}

pub(crate) fn birthday_from_born_at(born_at_ms: i64) -> Option<(u8, u8)> {
    if born_at_ms <= 0 {
        return None;
    }
    let utc = chrono::DateTime::from_timestamp_millis(born_at_ms)?;
    let local = utc.with_timezone(&Local);
    Some((
        u8::try_from(local.month()).ok()?,
        u8::try_from(local.day()).ok()?,
    ))
}

pub(crate) fn born_at_age_days(born_at_ms: i64) -> i64 {
    if born_at_ms <= 0 {
        return 0;
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0);
    (now - born_at_ms).max(0) / 86_400_000
}

pub(crate) fn stats_since_ms(range: StatsRange, now_ms: i64) -> i64 {
    let now = chrono::DateTime::from_timestamp_millis(now_ms)
        .map(|time| time.with_timezone(&Local))
        .unwrap_or_else(Local::now);
    let start = match range {
        StatsRange::Day => now.date_naive() - chrono::Duration::days(6),
        StatsRange::Week => {
            let week_start = now.date_naive()
                - chrono::Duration::days(i64::from(now.weekday().num_days_from_monday()));
            week_start - chrono::Duration::weeks(7)
        }
        StatsRange::Month => {
            let mut year = now.year();
            let mut month = now.month() as i32 - 5;
            while month <= 0 {
                month += 12;
                year -= 1;
            }
            chrono::NaiveDate::from_ymd_opt(year, month as u32, 1)
                .unwrap_or_else(|| now.date_naive())
        }
    };
    Local
        .from_local_datetime(&start.and_hms_opt(0, 0, 0).unwrap())
        .single()
        .map(|time| time.timestamp_millis())
        .unwrap_or(now_ms)
}

pub(crate) fn coin_history_buckets(
    save: &Option<NativeSave>,
    range: StatsRange,
    now_ms: i64,
) -> Vec<(String, i64, i64)> {
    let now = chrono::DateTime::from_timestamp_millis(now_ms)
        .map(|time| time.with_timezone(&Local).date_naive())
        .unwrap_or_else(|| Local::now().date_naive());
    let mut map: std::collections::HashMap<chrono::NaiveDate, (i64, i64)> =
        std::collections::HashMap::new();
    if let Some(save) = save
        && let Some(history) = save
            .owner
            .get("stats")
            .and_then(|stats| stats.get("coinHistory"))
            .and_then(Value::as_array)
    {
        for entry in history {
            let Some(at) = entry.get("at").and_then(Value::as_i64) else {
                continue;
            };
            let Some(delta) = entry.get("delta").and_then(Value::as_i64) else {
                continue;
            };
            let Some(time) = chrono::DateTime::from_timestamp_millis(at) else {
                continue;
            };
            let date = time.with_timezone(&Local).date_naive();
            let bucket = match range {
                StatsRange::Day => date,
                StatsRange::Week => {
                    date - chrono::Duration::days(i64::from(date.weekday().num_days_from_monday()))
                }
                StatsRange::Month => {
                    chrono::NaiveDate::from_ymd_opt(date.year(), date.month(), 1).unwrap_or(date)
                }
            };
            let slot = map.entry(bucket).or_default();
            if delta >= 0 {
                slot.0 += delta;
            } else {
                slot.1 += -delta;
            }
        }
    }
    let mut out = Vec::new();
    match range {
        StatsRange::Day => {
            for offset in (0..7).rev() {
                let date = now - chrono::Duration::days(offset);
                let (income, expense) = map.get(&date).copied().unwrap_or((0, 0));
                out.push((date.format("%m-%d").to_string(), income, expense));
            }
        }
        StatsRange::Week => {
            let this_week =
                now - chrono::Duration::days(i64::from(now.weekday().num_days_from_monday()));
            for offset in (0..8).rev() {
                let week = this_week - chrono::Duration::weeks(offset);
                let (income, expense) = map.get(&week).copied().unwrap_or((0, 0));
                out.push((week.format("%m-%d").to_string(), income, expense));
            }
        }
        StatsRange::Month => {
            let mut months = Vec::new();
            let mut year = now.year();
            let mut month = now.month() as i32;
            for _ in 0..6 {
                months.push(chrono::NaiveDate::from_ymd_opt(year, month as u32, 1).unwrap_or(now));
                month -= 1;
                if month == 0 {
                    month = 12;
                    year -= 1;
                }
            }
            for date in months.into_iter().rev() {
                let (income, expense) = map.get(&date).copied().unwrap_or((0, 0));
                out.push((date.format("%m月").to_string(), income, expense));
            }
        }
    }
    out
}

pub(crate) fn stats_coin_chart(entries: &[(String, i64, i64)]) -> Div {
    let max = entries
        .iter()
        .map(|(_, income, expense)| (*income).max(*expense))
        .max()
        .unwrap_or(1)
        .max(1) as f32;
    let mut chart = div().flex().items_end().justify_between().h(px(66.));
    for (label, income, expense) in entries {
        let income_h = ((*income as f32 / max) * 48.).max(2.);
        let expense_h = ((*expense as f32 / max) * 48.).max(2.);
        chart = chart.child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(2.))
                .child(
                    div()
                        .flex()
                        .items_end()
                        .gap(px(1.))
                        .child(
                            div()
                                .w(px(7.))
                                .h(px(income_h))
                                .rounded(px(2.))
                                .bg(rgb(theme::PRIMARY)),
                        )
                        .child(
                            div()
                                .w(px(7.))
                                .h(px(expense_h))
                                .rounded(px(2.))
                                .bg(rgb(TileColor::Red.hex())),
                        ),
                )
                .child(
                    div()
                        .text_size(px(7.))
                        .text_color(rgb(theme::TEXT_2))
                        .child(label.clone()),
                ),
        );
    }
    chart
}

pub(crate) fn stats_size_chart(buckets: [i64; 6]) -> Div {
    const LABELS: [&str; 6] = ["0-20", "20-40", "40-60", "60-80", "80-100", "100+"];
    let max = buckets.iter().copied().max().unwrap_or(1).max(1) as f32;
    let mut chart = div().flex().items_end().justify_between().h(px(66.));
    for (index, count) in buckets.iter().enumerate() {
        let height = ((*count as f32 / max) * 48.).max(2.);
        chart = chart.child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(2.))
                .child(
                    div()
                        .w(px(14.))
                        .h(px(height))
                        .rounded(px(3.))
                        .bg(rgb(TileColor::Blue.hex())),
                )
                .child(
                    div()
                        .text_size(px(6.5))
                        .text_color(rgb(theme::TEXT_2))
                        .child(LABELS[index]),
                ),
        );
    }
    chart
}

pub(crate) fn onboarding_progress(
    save: Option<&NativeSave>,
    view: &PanelView,
) -> (u8, String, String) {
    if let Some(save) = save
        && !view.onboarding_done
    {
        let step = save
            .pig
            .get("onboardingStep")
            .and_then(Value::as_u64)
            .map(|step| (step as u8).min(2))
            .unwrap_or(0);
        let name = save
            .pig
            .get("onboardingName")
            .and_then(Value::as_str)
            .filter(|name| !name.trim().is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| view.name.clone());
        let skin = save
            .pig
            .get("onboardingSkin")
            .and_then(Value::as_str)
            .filter(|skin| !skin.trim().is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| view.current_skin.clone());
        (step, name, skin)
    } else {
        (0, view.name.clone(), view.current_skin.clone())
    }
}

pub(crate) fn update_onboarding_progress_field(
    save: &mut NativeSave,
    step: u8,
    name: &str,
    skin: &str,
) {
    let pig = save.pig.as_object_mut().expect("pig object");
    pig.insert("onboardingStep".to_string(), Value::from(step));
    pig.insert(
        "onboardingName".to_string(),
        Value::String(name.to_string()),
    );
    pig.insert(
        "onboardingSkin".to_string(),
        Value::String(skin.to_string()),
    );
}

pub(crate) fn update_onboarding_field(save: &mut NativeSave, name: &str, skin: &str) {
    let pig = save.pig.as_object_mut().expect("pig object");
    pig.insert("name".to_string(), Value::String(name.to_string()));
    pig.insert("skin".to_string(), Value::String(skin.to_string()));
    pig.insert("onboardingDone".to_string(), Value::Bool(true));
    pig.insert("hatched".to_string(), Value::Bool(false));
    pig.insert("dead".to_string(), Value::Bool(false));
    pig.insert("stage".to_string(), Value::String("box".into()));
    pig.remove("onboardingStep");
    pig.remove("onboardingName");
    pig.remove("onboardingSkin");
}
