use crate::page::{PageMeta, PageMode};
use iced::widget::{column, container, row, scrollable, text, text_editor, text_input};
use iced::{Element, Fill, Length, highlighter};

pub enum Mode {}

impl PageMode for Mode {
    fn title(&self) -> &'static str {
        match *self {}
    }
    fn keywords(&self) -> &'static [&'static str] {
        match *self {}
    }
}

pub fn meta() -> PageMeta<Mode> {
    PageMeta {
        title: "URL Query Builder",
        keywords: &["url", "query", "params", "parameters", "http", "request"],
        modes: &[],
    }
}

pub struct QueryBuilder {
    query_string: String,
    params: Vec<(String, String)>,
    json_content: text_editor::Content,
}

impl Default for QueryBuilder {
    fn default() -> Self {
        Self {
            query_string: String::new(),
            params: vec![(String::new(), String::new())],
            json_content: text_editor::Content::with_text("{}"),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    QueryStringChanged(String),
    KeyChanged(usize, String),
    ValueChanged(usize, String),
    JsonEdit(text_editor::Action),
}

impl QueryBuilder {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::QueryStringChanged(s) => {
                self.query_string = s.trim().replace(' ', "+");
                // Strip leading ? or full URL prefix
                if let Some(rest) = self.query_string.strip_prefix('?') {
                    self.params = query_string_to_params(rest);
                } else if let Ok(url) = url::Url::parse(&self.query_string) {
                    let q = url.query().unwrap_or("").to_string();
                    self.query_string = q.clone();
                    self.params = query_string_to_params(&q);
                } else {
                    self.params = query_string_to_params(&self.query_string);
                }
                self.ensure_trailing_empty_row();
                self.sync_json_from_params();
            }

            Message::KeyChanged(i, s) => {
                if i < self.params.len() {
                    self.params[i].0 = s;
                }
                self.clean_up_empty_rows();
                self.ensure_trailing_empty_row();
                self.sync_query_string_from_params();
                self.sync_json_from_params();
            }

            Message::ValueChanged(i, s) => {
                if i < self.params.len() {
                    self.params[i].1 = s;
                }
                self.clean_up_empty_rows();
                self.ensure_trailing_empty_row();
                self.sync_query_string_from_params();
                self.sync_json_from_params();
            }

            Message::JsonEdit(action) => {
                let is_edit = action.is_edit();
                self.json_content.perform(action);

                if is_edit {
                    if let Some(new_params) = json_to_params(&self.json_content.text()) {
                        self.params = new_params;
                        self.ensure_trailing_empty_row();
                        self.sync_query_string_from_params();
                    }
                }
            }
        }
    }

    pub fn view(&self) -> Element<Message> {
        let query_input = text_input("key=value&key2=value2", &self.query_string)
            .on_input(Message::QueryStringChanged)
            .padding(8)
            .size(16)
            .font(crate::theme::monospace());

        let header = row![
            container(text("Key").size(14)).width(Fill).padding(4),
            container(text("Value").size(14)).width(Fill).padding(4),
        ]
        .spacing(4);

        let table_rows: Vec<Element<Message>> = self
            .params
            .iter()
            .enumerate()
            .map(|(i, (key, value))| {
                row![
                    text_input("key", key)
                        .on_input(move |s| Message::KeyChanged(i, s))
                        .font(crate::theme::monospace())
                        .size(14)
                        .padding(4)
                        .width(Fill),
                    text_input("value", value)
                        .on_input(move |s| Message::ValueChanged(i, s))
                        .font(crate::theme::monospace())
                        .size(14)
                        .padding(4)
                        .width(Fill),
                ]
                .spacing(4)
                .into()
            })
            .collect();

        let table = scrollable(column![header].extend(table_rows).spacing(2))
            .height(Length::FillPortion(1));

        let json_editor = text_editor(&self.json_content)
            .placeholder("JSON object...")
            .font(crate::theme::monospace())
            .highlight("json", highlighter::Theme::Base16Mocha)
            .on_action(Message::JsonEdit)
            .height(Length::FillPortion(1));

        column![query_input, table, json_editor]
            .spacing(8)
            .padding(8)
            .height(Fill)
            .into()
    }

    fn sync_query_string_from_params(&mut self) {
        self.query_string = params_to_query_string(&self.params);
    }

    fn sync_json_from_params(&mut self) {
        self.json_content = text_editor::Content::with_text(&params_to_json_string(&self.params));
    }

    fn ensure_trailing_empty_row(&mut self) {
        if self
            .params
            .last()
            .map_or(true, |(k, v)| !k.is_empty() || !v.is_empty())
        {
            self.params.push((String::new(), String::new()));
        }
    }

    fn clean_up_empty_rows(&mut self) {
        // Remove empty rows except the last one
        let len = self.params.len();
        if len <= 1 {
            return;
        }
        self.params
            .retain_mut_index(|i, (k, v)| i == len - 1 || !k.is_empty() || !v.is_empty());
    }
}

// --- Helper functions ---

fn params_to_query_string(params: &[(String, String)]) -> String {
    let non_empty: Vec<_> = params.iter().filter(|(k, _)| !k.is_empty()).collect();
    if non_empty.is_empty() {
        return String::new();
    }
    let mut serializer = url::form_urlencoded::Serializer::new(String::new());
    for (k, v) in &non_empty {
        serializer.append_pair(k, v);
    }
    serializer.finish()
}

fn str_to_json_value(s: &str) -> serde_json::Value {
    match s {
        "true" => serde_json::Value::Bool(true),
        "false" => serde_json::Value::Bool(false),
        _ => {
            if let Ok(n) = s.parse::<i64>() {
                serde_json::Value::Number(n.into())
            } else if let Ok(n) = s.parse::<f64>() {
                serde_json::Number::from_f64(n)
                    .map(serde_json::Value::Number)
                    .unwrap_or_else(|| serde_json::Value::String(s.to_string()))
            } else {
                serde_json::Value::String(s.to_string())
            }
        }
    }
}

fn json_value_to_str(v: &serde_json::Value) -> Option<String> {
    match v {
        serde_json::Value::String(s) => Some(s.clone()),
        serde_json::Value::Bool(b) => Some(b.to_string()),
        serde_json::Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn params_to_json_string(params: &[(String, String)]) -> String {
    let map: serde_json::Map<String, serde_json::Value> = params
        .iter()
        .filter(|(k, _)| !k.is_empty())
        .map(|(k, v)| (k.clone(), str_to_json_value(v)))
        .collect();
    serde_json::to_string_pretty(&map).unwrap_or_else(|_| "{}".to_string())
}

fn query_string_to_params(qs: &str) -> Vec<(String, String)> {
    url::form_urlencoded::parse(qs.as_bytes())
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect()
}

fn json_to_params(text: &str) -> Option<Vec<(String, String)>> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    let obj = value.as_object()?;
    let mut params = Vec::new();
    for (k, v) in obj {
        let s = json_value_to_str(v)?;
        params.push((k.clone(), s));
    }
    Some(params)
}

// Vec doesn't have retain_mut with index, so add a helper
trait RetainMutIndex<T> {
    fn retain_mut_index(&mut self, f: impl FnMut(usize, &mut T) -> bool);
}

impl<T> RetainMutIndex<T> for Vec<T> {
    fn retain_mut_index(&mut self, mut f: impl FnMut(usize, &mut T) -> bool) {
        let mut i = 0;
        self.retain_mut(|item| {
            let keep = f(i, item);
            i += 1;
            keep
        });
    }
}
