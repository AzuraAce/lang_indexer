/* simple Programming Languages Indexer
for a given dir return the number of Projects written in
a Lang by searching the src/ subdir */

use std::io::{stdin, stdout, Write};
use std::path::Path;
use std::ffi::OsString;
use std::process::exit;

fn main() {
  print!("Enter (relative) Path to search: ");
  stdout().flush().expect("Error: failed to flush");
  let mut path = String::new();
  stdin().read_line(&mut path).expect("Error: failed to read line");
  let path = Path::new(path.trim());

  let mut lang_vec: Vec<(OsString, u32, Vec<OsString>)> = Vec::new();
  let sub_dirs = path.read_dir().unwrap_or_else(|e| {
    eprintln!("Error: failed to read dir {}: {e}", path.display());
    exit(1);
  });

  for sub_dir in sub_dirs {
    let sub_dir = sub_dir.unwrap_or_else(|e| {
      eprintln!("Error: failed to read subdir: {e}");
      exit(1);
    }).path();
    if !sub_dir.is_dir() {
      continue;
    }

    /* TODO: index projects without src/ subdir */
    let src = sub_dir.join("src");
    if src.is_dir() {
      let mut ext_vec: Vec<(OsString, u32)> = Vec::new();
      let src_dirs = src.read_dir().unwrap_or_else(|e| {
        eprintln!("Error: failed to open {}: {e}", src.display());
        exit(1);
      });

      for src_entry in src_dirs {
        let src_entry = src_entry.unwrap_or_else(|e| {
          eprintln!("Error: failed to open src/ subdir: {e}");
          exit(1);
        }).path();

        match src_entry.extension() {
          Some(ext) => match ext_vec.iter_mut().find(|(key,_)| key == ext) {
            Some((_, count)) => *count += 1, /* if we find same extension increase occurence counter */
            None => ext_vec.push((ext.to_os_string(), 1)), /* else this is first time we see extension */
          },
          None => continue,
        };
      }

      match ext_vec.iter().max_by_key(|(_,count)| count) {
        Some((key_src, _)) => match lang_vec.iter_mut().find(|(key,_,_)| key == key_src) {
          Some((_, count, dirs)) => {
            *count += 1;
            dirs.push(sub_dir.file_name()
                      .expect("Error: failed to read entry")
                      .to_os_string());
          },
          None => lang_vec.push((key_src.to_os_string(), 1,
                                 vec![sub_dir.file_name()
                                      .expect("Error: failed to read entry")
                                      .to_os_string()])),
        },
        None => continue,
      }
    }
  }

  lang_vec.sort_by_key(|(_,count,_)| std::cmp::Reverse(*count));
  for (lang, count, dirs) in lang_vec.iter() {
    match lang.to_string_lossy() {
      lang_str => {
        print!("lang: {lang_str} - count: {count} in ");

        for dir in dirs {
          print!("{}/ ", dir.to_string_lossy());
        }

        print!("\n");
      }
    }
  }
}
