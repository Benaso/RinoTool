pub struct NodeItem {
    pub base: NodeItem,
    pub node_type: String,
}

pub trait NodeItem {
    // 返回节点唯一id
    fn getId(&self) -> &str;
    
    // 返回节点名
    fn getName(&self) -> &str;
    
    // 是否可执行
    fn isExecutable(&self) -> bool; 
    
    // 执行逻辑
    fn execute(&self) -> Result<(), String>;
}
 