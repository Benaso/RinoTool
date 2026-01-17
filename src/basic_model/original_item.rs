use std::collections::HashMap;

/*
 * 最原始的节点 / 连接公共基类
 */
#[derive(Debug, Clone)]
pub struct OriginalFlowItem {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub prev: Vec<String>,
    pub next: Vec<String>,
    pub meta: HashMap<String, String>,
}
