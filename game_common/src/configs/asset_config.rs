use bevy::prelude::Resource;

#[derive(Resource)]
pub struct MyAssetConfig {
    pub file_path: String
}

impl Default for MyAssetConfig {
    fn default() -> Self {
        MyAssetConfig {file_path: String::from("../assets")}
    }
}

impl MyAssetConfig {
    pub fn new(file_path: String) -> Self {
        return MyAssetConfig {file_path: file_path};
    }    
}
