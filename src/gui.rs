//! Json Assistant 图形界面入口（egui）。
//! 支持多文件横向 Tab：每个 Tab（如 View 1、View 2）拥有独立的
//! 输入 JSON、输出结果与参数状态，可相互切换、关闭（×）或新增（+）。

use eframe::egui;
use json_assistant::json::{parse_lenient, to_string_pretty};
use json_assistant::processor::{beautify, delete, minify, to_table, to_tree};
use json_assistant::query::{
    move_current, query, search, segment_lines, QueryLanguage, SearchResult, TextSegment,
};

/// 左侧功能 Tab：美化、压缩、树化、查询、表格化、删除。
const FUNCTION_TABS: [&str; 6] = ["美化", "压缩", "树化", "查询", "表格化", "删除"];

/// 查询模式：关键词搜索（类似 IDE 查找）或表达式查询（JSONPath/JMESPath）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum QueryMode {
    #[default]
    Keyword,
    Expression,
}

/// 单个文件/视图 Tab 的独立状态。
struct TabState {
    /// Tab 标题，例如 "View 1" 或打开的文件名
    name: String,
    /// 当前选中的功能 Tab 索引（对应 FUNCTION_TABS）
    func_tab: usize,
    input: String,
    output: String,
    indent: String,
    expr: String,
    lang: String,
    paths: String,
    /// 查询模式（仅在“查询”功能 Tab 下有效）
    query_mode: QueryMode,
    /// 关键词搜索的关键词
    search_keyword: String,
    /// 关键词搜索是否区分大小写
    search_case_sensitive: bool,
    /// 关键词搜索结果（缓存，用于渲染高亮与跳转）
    search_result: Option<SearchResult>,
}

impl TabState {
    fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            func_tab: 0,
            input: String::new(),
            output: String::new(),
            indent: "  ".to_string(),
            expr: String::new(),
            lang: "jsonpath".to_string(),
            paths: String::new(),
            query_mode: QueryMode::default(),
            search_keyword: String::new(),
            search_case_sensitive: false,
            search_result: None,
        }
    }
}

struct App {
    /// 所有打开的文件/视图 Tab
    tabs: Vec<TabState>,
    /// 当前激活的 Tab 索引
    active: usize,
}

impl Default for App {
    fn default() -> Self {
        let mut tabs = Vec::new();
        tabs.push(TabState::new("View 1"));
        Self { tabs, active: 0 }
    }
}

impl App {
    /// 生成下一个默认视图名称，例如 View 2、View 3。
    fn next_view_name(&self) -> String {
        format!("View {}", self.tabs.len() + 1)
    }

    fn current_func_tab(&self) -> usize {
        self.tabs[self.active].func_tab
    }

    fn set_func_tab(&mut self, i: usize) {
        self.tabs[self.active].func_tab = i;
    }

    fn current_output_mut(&mut self) -> &mut String {
        &mut self.tabs[self.active].output
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 顶部：标题 + 横向文件 Tab 栏（View 1 / View 2 / … / × / +）
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Json Assistant");
                ui.separator();

                egui::ScrollArea::horizontal().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let mut close_idx: Option<usize> = None;

                        for (i, tab) in self.tabs.iter().enumerate() {
                            let selected = i == self.active;
                            ui.horizontal(|ui| {
                                if ui.selectable_label(selected, &tab.name).clicked() {
                                    self.active = i;
                                }
                                // × 关闭按钮
                                if ui.button("×").clicked() {
                                    close_idx = Some(i);
                                }
                            });
                        }

                        if ui.button("+").clicked() {
                            let name = self.next_view_name();
                            self.tabs.push(TabState::new(name));
                            self.active = self.tabs.len() - 1;
                        }

                        // 处理关闭（在循环之后，避免借用冲突）
                        if let Some(idx) = close_idx {
                            self.tabs.remove(idx);
                            if self.tabs.is_empty() {
                                self.tabs.push(TabState::new(self.next_view_name()));
                                self.active = 0;
                            } else if self.active >= self.tabs.len() {
                                self.active = self.tabs.len() - 1;
                            }
                        }
                    });
                });
            });
        });

        // 左侧：功能 Tab 选择（作用于当前激活的文件 Tab）
        egui::SidePanel::left("sidebar").default_width(120.0).show(ctx, |ui| {
            ui.vertical(|ui| {
                for (i, name) in FUNCTION_TABS.iter().enumerate() {
                    let selected = self.current_func_tab() == i;
                    if ui.selectable_label(selected, *name).clicked() {
                        self.set_func_tab(i);
                        self.current_output_mut().clear();
                    }
                }
                ui.separator();
                ui.label("已打开文件：");
                ui.label(self.tabs.len().to_string());
            });
        });

        // 中央：当前文件 Tab 的内容（独立的输入/输出/参数）
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                let tab = &mut self.tabs[self.active];
                let current = FUNCTION_TABS[tab.func_tab];

                ui.heading(&tab.name);
                ui.separator();

                ui.label("输入 JSON：");
                ui.add_sized([ui.available_width(), 160.0], egui::TextEdit::multiline(&mut tab.input));

                ui.collapsing("参数设置", |ui| {
                    match current {
                        "美化" => {
                            ui.label("缩进：");
                            ui.text_edit_singleline(&mut tab.indent);
                        }
                        "查询" => {
                            ui.horizontal(|ui| {
                                ui.label("模式：");
                                if ui
                                    .selectable_label(tab.query_mode == QueryMode::Keyword, "关键词搜索")
                                    .clicked()
                                {
                                    tab.query_mode = QueryMode::Keyword;
                                    tab.search_result = None;
                                }
                                if ui
                                    .selectable_label(
                                        tab.query_mode == QueryMode::Expression,
                                        "表达式查询",
                                    )
                                    .clicked()
                                {
                                    tab.query_mode = QueryMode::Expression;
                                    tab.search_result = None;
                                }
                            });

                            match tab.query_mode {
                                QueryMode::Keyword => {
                                    ui.horizontal(|ui| {
                                        ui.label("关键词：");
                                        ui.text_edit_singleline(&mut tab.search_keyword);
                                        ui.checkbox(
                                            &mut tab.search_case_sensitive,
                                            "区分大小写",
                                        );
                                        if ui.button("查找").clicked() {
                                            if let Ok(value) =
                                                parse_lenient(&tab.input)
                                            {
                                                let pretty =
                                                    to_string_pretty(&value, "  ");
                                                if let Ok(result) = search(
                                                    &pretty,
                                                    &tab.search_keyword,
                                                    tab.search_case_sensitive,
                                                ) {
                                                    tab.search_result = Some(result);
                                                }
                                            }
                                        }
                                    });
                                    ui.horizontal(|ui| {
                                        if ui.button("上一个").clicked() {
                                            if let Some(ref mut r) = tab.search_result {
                                                move_current(r, -1);
                                            }
                                        }
                                        if ui.button("下一个").clicked() {
                                            if let Some(ref mut r) = tab.search_result {
                                                move_current(r, 1);
                                            }
                                        }
                                        if let Some(ref r) = tab.search_result {
                                            ui.label(format!("{} / {}", r.current + 1, r.total()));
                                        } else {
                                            ui.label("0 / 0");
                                        }
                                    });
                                }
                                QueryMode::Expression => {
                                    ui.horizontal(|ui| {
                                        ui.label("语言：");
                                        ui.radio_value(
                                            &mut tab.lang,
                                            "jsonpath".to_string(),
                                            "JSONPath",
                                        );
                                        ui.radio_value(
                                            &mut tab.lang,
                                            "jmespath".to_string(),
                                            "JMESPath",
                                        );
                                    });
                                    ui.label("表达式：");
                                    ui.text_edit_singleline(&mut tab.expr);
                                }
                            }
                        }
                        "删除" => {
                            ui.label("删除路径（JSONPath，逗号分隔）：");
                            ui.text_edit_singleline(&mut tab.paths);
                            ui.label("例如：$.a,$.b[0]");
                        }
                        _ => {
                            ui.label("（无额外参数）");
                        }
                    }
                });

                ui.separator();

                if ui.button("执行").clicked() {
                    let result = match current {
                        "美化" => beautify(&tab.input, &tab.indent),
                        "压缩" => minify(&tab.input),
                        "树化" => to_tree(&tab.input),
                        "查询" => {
                            match tab.query_mode {
                                QueryMode::Keyword => {
                                    if let Ok(value) = parse_lenient(&tab.input) {
                                        let pretty = to_string_pretty(&value, "  ");
                                        match search(
                                            &pretty,
                                            &tab.search_keyword,
                                            tab.search_case_sensitive,
                                        ) {
                                            Ok(result) => {
                                                tab.search_result = Some(result);
                                                if let Some(ref sr) = tab.search_result {
                                                    let lines =
                                                        segment_lines(&pretty, sr);
                                                    tab.output =
                                                        render_highlighted_json(&lines);
                                                }
                                            }
                                            Err(e) => {
                                                tab.output = format!("错误：{e}");
                                            }
                                        }
                                    } else {
                                        tab.output = "错误：无法解析 JSON 输入".to_string();
                                    }
                                    Ok(tab.output.clone())
                                }
                                QueryMode::Expression => {
                                    let lang = if tab.lang == "jsonpath" {
                                        QueryLanguage::JsonPath
                                    } else {
                                        QueryLanguage::JmesPath
                                    };
                                    query(&tab.input, &tab.expr, lang)
                                }
                            }
                        }
                        "表格化" => to_table(&tab.input),
                        "删除" => delete(&tab.input, &tab.paths),
                        _ => Ok("未知功能".to_string()),
                    };
                    tab.output = match result {
                        Ok(s) => s,
                        Err(e) => format!("错误：{e}"),
                    };
                }

                ui.separator();
                ui.label("输出结果：");

                if current == "查询" && tab.query_mode == QueryMode::Keyword {
                    if let Some(ref sr) = tab.search_result {
                        if let Ok(value) = parse_lenient(&tab.input) {
                            let pretty = to_string_pretty(&value, "  ");
                            let lines = segment_lines(&pretty, sr);
                            egui::ScrollArea::vertical().show(ui, |ui| {
                                if lines.is_empty() || sr.is_empty() {
                                    ui.label("未找到匹配项");
                                } else {
                                    for segments in &lines {
                                        ui.horizontal(|ui| {
                                            for seg in segments {
                                                let mut rich =
                                                    egui::RichText::new(&seg.text);
                                                if seg.highlighted {
                                                    rich =
                                                        rich.background_color(egui::Color32::from_rgb(
                                                            100, 150, 255,
                                                        ));
                                                    if seg.current {
                                                        rich = rich
                                                            .background_color(egui::Color32::from_rgb(
                                                                60, 100, 200,
                                                            ))
                                                            .strong();
                                                    }
                                                }
                                                ui.label(rich);
                                            }
                                        });
                                    }
                                }
                            });
                        } else {
                            ui.label("错误：无法解析 JSON 输入");
                        }
                    } else {
                        ui.add_sized(
                            [ui.available_width(), 200.0],
                            egui::TextEdit::multiline(&mut tab.output),
                        );
                    }
                } else {
                    ui.add_sized(
                        [ui.available_width(), 200.0],
                        egui::TextEdit::multiline(&mut tab.output),
                    );
                }
            });
        });
    }
}

fn main() -> eframe::Result {
    eframe::run_native(
        "Json Assistant",
        eframe::NativeOptions::default(),
        Box::new(|cc| {
            setup_fonts(&cc.egui_ctx);
            Ok(Box::new(App::default()))
        }),
    )
}

/// 注册 CJK 字体回退，避免中文显示为方框。
fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "noto_sans_sc".to_owned(),
        egui::FontData::from_static(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/fonts/NotoSansSC-Regular.ttf"
        ))),
    );
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .push("noto_sans_sc".to_owned());
    ctx.set_fonts(fonts);
}

/// 将按行分段的高亮结果渲染为纯文本字符串，高亮部分用 `<<` `>>` 标记。
/// 主要用于给 `tab.output` 赋值；实际高亮渲染在 egui 中直接完成。
fn render_highlighted_json(lines: &[Vec<TextSegment>]) -> String {
    let mut out = String::new();
    for (line_idx, segments) in lines.iter().enumerate() {
        if line_idx > 0 {
            out.push('\n');
        }
        for seg in segments {
            if seg.highlighted {
                out.push_str("<<");
                out.push_str(&seg.text);
                out.push_str(">>");
            } else {
                out.push_str(&seg.text);
            }
        }
    }
    out
}
