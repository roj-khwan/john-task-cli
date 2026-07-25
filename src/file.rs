use directories::projectdirs;
use std::fs;
use std::path::pathbuf;

pub fn get_file_path(
    filename: String    
) -> pathbuf {
    let proj_dirs = projectdirs::from("io", "manhattan-femboy", "john_task_cli")
        .expect("could not find system data directory");
    
    let data_dir = proj_dirs.data_dir();
    fs::create_dir_all(data_dir).expect("failed to create data directory");
    
    data_dir.join(filename)
}
