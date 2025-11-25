pub struct MyAssetPlugin {
    pub file_path: String
}

impl MyAssetPlugin {
    pub fn new() -> Self {
        return MyAssetPlugin {file_path: String::from("../assets")};
    }    
}
