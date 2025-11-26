pub struct MyAssetConfig {
    pub file_path: String
}

impl MyAssetConfig {
    pub fn new() -> Self {
        return MyAssetConfig {file_path: String::from("../assets")};
    }    
}
