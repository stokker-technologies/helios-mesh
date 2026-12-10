/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// Compile-time channel storage and job catalogs for the Helios Mesh facade; both go when lanes replace channels.

/* === Modules === */

mod channels;

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports

// Third Party Imports
use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{ItemEnum, parse_macro_input};

// Local Imports

/* === Constants === */

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

/* === Enums === */

/* === Traits === */

/* === Implementations === */

/* === Public Functions === */

#[proc_macro_attribute]
pub fn node(args: TokenStream, item: TokenStream) -> TokenStream {
    if !args.is_empty() {
        return syn::Error::new(proc_macro2::Span::call_site(), "this attribute takes no arguments").into_compile_error().into();
    }
    let item = parse_macro_input!(item as syn::Item);
    let result = match item {
        syn::Item::Struct(node) => channels::expand(&node),
        other => Err(syn::Error::new_spanned(other, "expected a node struct with Channel fields")),
    };
    result.unwrap_or_else(syn::Error::into_compile_error).into()
}

#[proc_macro_attribute]
pub fn jobs(args: TokenStream, item: TokenStream) -> TokenStream {
    if !args.is_empty() {
        return syn::Error::new(proc_macro2::Span::call_site(), "this attribute takes no arguments").into_compile_error().into();
    }
    let catalog = parse_macro_input!(item as ItemEnum);
    expand_jobs(&catalog).unwrap_or_else(syn::Error::into_compile_error).into()
}

/* === Private Functions === */

fn module_name(name: &str) -> String {
    let chars: Vec<_> = name.chars().collect();
    let mut result = String::new();
    for (index, character) in chars.iter().copied().enumerate() {
        if character.is_uppercase()
            && index > 0
            && (chars[index - 1].is_lowercase()
                || chars[index - 1].is_numeric()
                || chars.get(index + 1).is_some_and(|next| next.is_lowercase()))
        {
            result.push('_');
        }
        result.extend(character.to_lowercase());
    }
    result
}

fn expand_jobs(catalog: &ItemEnum) -> syn::Result<proc_macro2::TokenStream> {
    if !catalog.generics.params.is_empty() || catalog.variants.is_empty() {
        return Err(syn::Error::new_spanned(catalog, "a job catalog needs concrete job variants"));
    }
    let mut variants = Vec::new();
    let mut types = Vec::new();
    let mut payloads = std::collections::BTreeSet::new();
    for variant in &catalog.variants {
        let syn::Fields::Unnamed(fields) = &variant.fields else {
            return Err(syn::Error::new_spanned(variant, "expected Variant(JobType)"));
        };
        if fields.unnamed.len() != 1 {
            return Err(syn::Error::new_spanned(variant, "expected one job type"));
        }
        let ty = &fields.unnamed[0].ty;
        if !payloads.insert(quote!(#ty).to_string()) {
            return Err(syn::Error::new_spanned(
                ty,
                "duplicate job payload type: automatic conversion requires one variant per payload type; use distinct wrapper types",
            ));
        }

        variants.push(&variant.ident);
        types.push(ty);
    }
    let name = &catalog.ident;
    let first = types[0];
    let modules: Vec<_> = variants.iter().map(|variant| format_ident!("{}", module_name(&variant.to_string()))).collect();
    Ok(quote! {
        #(mod #modules;)*
        #(pub use #modules::#types;)*
        #catalog

        #(
            impl From<#types> for #name {
                fn from(job: #types) -> Self { Self::#variants(job) }
            }
        )*

        impl helios_mesh::Job for #name {
            type Resources = <#first as helios_mesh::Job>::Resources;
            fn timeout(&self) -> Option<helios_mesh::Duration> {
                match self { #(Self::#variants(job) => helios_mesh::Job::timeout(job)),* }
            }
            fn initialize(&self, resources: &Self::Resources) -> Result<(), helios_mesh::RequestError> {
                match self { #(Self::#variants(job) => helios_mesh::Job::initialize(job, resources)),* }
            }
            async fn run(&mut self, resources: &mut Self::Resources, cx: &mut helios_mesh::JobContext) -> Result<(), helios_mesh::RequestError> {
                match self { #(Self::#variants(job) => helios_mesh::Job::run(job, resources, cx).await),* }
            }
            async fn cleanup(&mut self, resources: &mut Self::Resources, outcome: &Result<(), helios_mesh::JobError>) -> Result<(), helios_mesh::RequestError> {
                match self { #(Self::#variants(job) => helios_mesh::Job::cleanup(job, resources, outcome).await),* }
            }
        }
    })
}

/* === Tests === */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_names_jobs() {
        assert_eq!(module_name("TurnTo"), "turn_to");
        assert_eq!(module_name("USBRelay"), "usb_relay");
    }

    #[test]
    fn rejects_ambiguous_conversions() {
        let duplicate: ItemEnum = syn::parse_quote! {
            enum Jobs { First(Pulse), Second(Pulse) }
        };
        let error = expand_jobs(&duplicate).unwrap_err();
        assert!(error.to_string().contains("duplicate job payload type"));
        assert!(error.to_string().contains("distinct wrapper types"));
    }

    #[test]
    fn rejects_invalid_entries() {
        let empty: ItemEnum = syn::parse_quote! { enum Jobs {} };
        assert!(expand_jobs(&empty).is_err());
        let invalid: ItemEnum = syn::parse_quote! { enum Jobs { Pulse } };
        assert!(expand_jobs(&invalid).is_err());
    }
}
