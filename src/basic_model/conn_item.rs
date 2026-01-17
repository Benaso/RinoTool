/*
 * 流程连接基础类定义
 */
 
// 流程连接定义 
#[derive(Debug, Clone)]
pub struct FlowConnItem {
    pub base: NodeItem,
    pub conn_type: String,
}


// 流程连接函数特征定义
pub trait FlowConn {
    // 返回连接唯一id
    fn getId(&self) -> &str;

    // 返回连接名称
    fn getName(&self) -> &str;

    // 返回连接元数据
    fn getMeta(&self) -> &HashMap<String, String>;
}
