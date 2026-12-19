//! # embed

// The MIT License (MIT)
//
// Copyright (c) 2018 pyros2097
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.
#![forbid(unsafe_code)]

extern crate embed_macros;
pub use embed_macros::*;

pub use embed_utils::{EmbeddedFile, Metadata};

#[doc(hidden)]
pub extern crate embed_utils as utils;

/// A directory of binary assets.
///
/// The files in the specified folder will be embedded into the executable in
/// release builds. Debug builds will read the data from the file system at
/// runtime.
///
/// This trait is meant to be derived like so:
/// ```
/// use embed::Embed;
///
/// #[derive(Embed)]
/// #[folder = "examples/public/"]
/// struct Asset;
///
/// fn main() {}
/// ```
pub trait AssetEmbed {
    /// Get an embedded file and its metadata.
    ///
    /// If the feature `debug-embed` is enabled or the binary was compiled in
    /// release mode, the file information is embedded in the binary and the file
    /// data is returned as a `Cow::Borrowed(&'static [u8])`.
    ///
    /// Otherwise, the information is read from the file system on each call and
    /// the file data is returned as a `Cow::Owned(Vec<u8>)`.
    fn get(file_path: &str) -> Option<EmbeddedFile>;

    /// Iterates over the file paths in the folder.
    ///
    /// If the feature `debug-embed` is enabled or the binary is compiled in
    /// release mode, a static array containing the list of relative file paths
    /// is used.
    ///
    /// Otherwise, the files are listed from the file system on each call.
    fn iter() -> impl Iterator<Item = std::borrow::Cow<'static, str>> + 'static;
}

pub use AssetEmbed as Embed;

/// An iterator over filenames.
///
/// This enum exists for optimization purposes, to avoid boxing the iterator in
/// some cases. Do not try and match on it, as different variants will exist
/// depending on the compilation context.
pub enum Filenames {
    /// Release builds use a named iterator type, which can be stack-allocated.
    Embedded(std::slice::Iter<'static, &'static str>),
}

impl Iterator for Filenames {
    type Item = std::borrow::Cow<'static, str>;
    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Filenames::Embedded(names) => names.next().map(|x| std::borrow::Cow::from(*x)),
        }
    }
}
