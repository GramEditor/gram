//! # embed_macros
#![recursion_limit = "1024"]
#![forbid(unsafe_code)]
#[macro_use]
extern crate quote;
extern crate proc_macro;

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

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;

use embed_utils::{FileEntry, PathMatcher, get_files, read_file_from_fs};
use std::{collections::BTreeMap, env, path::Path};
use syn::{Data, DeriveInput, Expr, ExprLit, Fields, Lit, Meta, MetaNameValue, parse_macro_input};

#[allow(clippy::too_many_arguments)]
fn generate_assets(
    ident: &syn::Ident,
    absolute_folder_path: Option<String>,
    prefix: Option<String>,
    includes: Vec<String>,
    excludes: Vec<String>,
    metadata_only: bool,
    crate_path: &syn::Path,
) -> TokenStream2 {
    let mut match_values = BTreeMap::new();
    let mut list_values = Vec::<String>::new();

    let includes: Vec<&str> = includes.iter().map(AsRef::as_ref).collect();
    let excludes: Vec<&str> = excludes.iter().map(AsRef::as_ref).collect();
    let matcher = PathMatcher::new(&includes, &excludes);
    let entries = absolute_folder_path
        .map(|v| get_files(v, matcher))
        .into_iter()
        .flatten();
    for FileEntry {
        rel_path,
        full_canonical_path,
    } in entries
    {
        match_values.insert(
            rel_path.clone(),
            embed_file(&full_canonical_path, metadata_only, crate_path),
        );

        list_values.push(if let Some(prefix) = prefix.as_ref() {
            format!("{}{}", prefix, rel_path)
        } else {
            rel_path
        });
    }

    let array_len = list_values.len();

    let handle_prefix = if let Some(prefix) = prefix.as_ref() {
        quote! {
          let file_path = file_path.strip_prefix(#prefix)?;
        }
    } else {
        TokenStream2::new()
    };
    let match_values = match_values.into_iter().map(|(path, bytes)| {
        quote! {
            (#path, #bytes),
        }
    });
    let (entry_type, return_type) = (
        quote! { #crate_path::EmbeddedFile },
        quote! { #crate_path::EmbeddedFile },
    );
    let get_value = quote! {|idx| ENTRIES[idx].1.clone()};
    let impls = quote! {
        /// Get an embedded file and its metadata.
        pub fn get(file_path: &str) -> ::std::option::Option<#crate_path::EmbeddedFile> {
          #ident::__file(file_path)
        }
    };
    quote! {
        impl #ident {
            fn __file(file_path: &str) -> ::std::option::Option<#return_type> {
                #handle_prefix
                let key = file_path.replace("\\", "/");
                static ENTRIES: &'static [(&'static str, #entry_type)] = &[
                    #(#match_values)*];
                let position = ENTRIES.binary_search_by_key(&key.as_str(), |entry| entry.0);
                position.ok().map(#get_value)
            }

            #impls

            fn names() -> ::std::slice::Iter<'static, &'static str> {
                const ITEMS: [&str; #array_len] = [#(#list_values),*];
                ITEMS.iter()
            }

            /// Iterates over the file paths in the folder.
            pub fn iter() -> impl ::std::iter::Iterator<Item = ::std::borrow::Cow<'static, str>> + 'static {
                Self::names().map(|x| ::std::borrow::Cow::from(*x))
            }
        }

        impl #crate_path::AssetEmbed for #ident {
          fn get(file_path: &str) -> ::std::option::Option<#crate_path::EmbeddedFile> {
            #ident::get(file_path)
          }
          fn iter() -> #crate_path::Filenames {
            #crate_path::Filenames::Embedded(#ident::names())
          }
        }
    }
}

fn embed_file(full_canonical_path: &str, metadata_only: bool, crate_path: &syn::Path) -> TokenStream2 {
    let file = read_file_from_fs(Path::new(full_canonical_path)).expect("File should be readable");
    let hash = file.metadata.sha256_hash();
    let (last_modified, created) = (
        quote! { ::std::option::Option::Some(0u64) },
        quote! { ::std::option::Option::Some(0u64) },
    );
    let embedding_code = if metadata_only {
        quote! {
            const BYTES: &'static [u8] = &[];
        }
    } else {
        quote! {
          const BYTES: &'static [u8] = include_bytes!(#full_canonical_path);
        }
    };
    quote! {
      {
        #embedding_code

        #crate_path::EmbeddedFile {
            data: ::std::borrow::Cow::Borrowed(BYTES),
            metadata: #crate_path::utils::__embed_metadata!([#(#hash),*], #last_modified, #created, #crate_path::__mimetype_of!(#full_canonical_path))
        }
      }
    }
}

/// Find all pairs of the `name = "value"` attribute from the derive input
fn find_attribute_values(ast: &syn::DeriveInput, attr_name: &str) -> Vec<String> {
    ast.attrs
        .iter()
        .filter(|value| value.path().is_ident(attr_name))
        .filter_map(|attr| match &attr.meta {
            Meta::NameValue(MetaNameValue {
                value: Expr::Lit(ExprLit { lit: Lit::Str(val), .. }),
                ..
            }) => Some(val.value()),
            _ => None,
        })
        .collect()
}

fn find_bool_attribute(ast: &syn::DeriveInput, attr_name: &str) -> Option<bool> {
    ast.attrs
        .iter()
        .find(|value| value.path().is_ident(attr_name))
        .and_then(|attr| match &attr.meta {
            Meta::NameValue(MetaNameValue {
                value: Expr::Lit(ExprLit {
                    lit: Lit::Bool(val), ..
                }),
                ..
            }) => Some(val.value()),
            _ => None,
        })
}

fn impl_asset_embed(ast: &syn::DeriveInput) -> syn::Result<TokenStream2> {
    match ast.data {
        Data::Struct(ref data) => match data.fields {
            Fields::Unit => {}
            _ => {
                return Err(syn::Error::new_spanned(
                    ast,
                    "AssetEmbed can only be derived for unit structs",
                ));
            }
        },
        _ => {
            return Err(syn::Error::new_spanned(
                ast,
                "AssetEmbed can only be derived for unit structs",
            ));
        }
    };

    let crate_path: syn::Path = find_attribute_values(ast, "crate_path")
        .last()
        .map_or_else(|| syn::parse_str("embed").unwrap(), |v| syn::parse_str(v).unwrap());

    let mut folder_paths = find_attribute_values(ast, "folder");
    if folder_paths.len() != 1 {
        return Err(syn::Error::new_spanned(
            ast,
            "#[derive(AssetEmbed)] must contain one attribute like this #[folder = \"examples/public/\"]",
        ));
    }
    let folder_path = folder_paths.remove(0);

    let prefix = find_attribute_values(ast, "prefix").into_iter().next();
    let includes = find_attribute_values(ast, "include");
    let excludes = find_attribute_values(ast, "exclude");
    let metadata_only = find_bool_attribute(ast, "metadata_only").unwrap_or(false);
    let allow_missing = find_bool_attribute(ast, "allow_missing").unwrap_or(false);

    let folder_path = Some(folder_path);

    let absolute_folder_path = if let Some(folder_path) = folder_path {
        let absolute_folder_path = if Path::new(&folder_path).is_relative() {
            Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap())
                .join(&folder_path)
                .to_str()
                .unwrap()
                .to_owned()
        } else {
            folder_path
        };

        if !Path::new(&absolute_folder_path).exists() && !allow_missing {
            let mut message = format!(
                "#[derive(AssetEmbed)] folder '{}' does not exist. cwd: '{}'",
                absolute_folder_path,
                std::env::current_dir().unwrap().to_str().unwrap()
            );

            // Add a message about the interpolate-folder-path feature if the path may
            // include a variable
            if absolute_folder_path.contains('$') {
                message += "\nA variable has been detected.";
            }

            return Err(syn::Error::new_spanned(ast, message));
        };
        Some(absolute_folder_path)
    } else {
        None
    };

    Ok(generate_assets(
        &ast.ident,
        absolute_folder_path,
        prefix,
        includes,
        excludes,
        metadata_only,
        &crate_path,
    ))
}

#[proc_macro_derive(
    AssetEmbed,
    attributes(folder, prefix, include, exclude, allow_missing, metadata_only, crate_path)
)]
pub fn derive_input_object(input: TokenStream) -> TokenStream {
    let ast = parse_macro_input!(input as DeriveInput);
    match impl_asset_embed(&ast) {
        Ok(ok) => ok.into(),
        Err(e) => e.to_compile_error().into(),
    }
}
