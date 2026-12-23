//! Embeds the Windows resources of perftray.exe. The app icon shows in Task Manager and Explorer.
//! The version (description, version, author, copyright) shows under Properties > Details, and
//! Windows uses the description as the app name. The manifest asks for Common Controls 6, which
//! draws the tooltip of the overlays in the Windows 11 style. The GNU toolchain has no resource
//! compiler, so this script writes the COFF resource object itself.

#[path = "src/meter_pixels.rs"]
mod meter_pixels;

use std::env;
use std::fs;
use std::path::PathBuf;

const PRODUCT_NAME: &str = "PerfTray";
const COPYRIGHT_YEAR: u32 = 2026;
const LANGUAGE_EN_US: u16 = 0x0409;
const CODE_PAGE_UNICODE: u16 = 0x04B0;
const RT_ICON: u32 = 3;
const RT_GROUP_ICON: u32 = 14;
const RT_VERSION: u32 = 16;
const RT_MANIFEST: u32 = 24;
/// The id that Windows reads the manifest of an exe from.
const PROCESS_MANIFEST_ID: u32 = 1;
const ICON_SIZES: [i32; 5] = [16, 24, 32, 48, 64];
const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0"
        processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
</assembly>
"#;

struct Resource {
    kind: u32,
    id: u32,
    data: Vec<u8>,
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=src/meter_pixels.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut resources = icon_resources();
    resources.push(Resource { kind: RT_VERSION, id: 1, data: version_info() });
    resources.push(Resource { kind: RT_MANIFEST, id: PROCESS_MANIFEST_ID, data: MANIFEST.as_bytes().to_vec() });
    let object = resource_object(&resources);
    let path = PathBuf::from(env::var("OUT_DIR").expect("cargo sets OUT_DIR")).join("resources.o");
    fs::write(&path, object).expect("write the resource object");
    println!("cargo:rustc-link-arg-bins={}", path.display());
}

/// One RT_ICON image for each size, and the RT_GROUP_ICON directory that lists them.
fn icon_resources() -> Vec<Resource> {
    let images: Vec<Resource> = (1..)
        .zip(ICON_SIZES)
        .map(|(id, size)| Resource { kind: RT_ICON, id, data: icon_image(size) })
        .collect();
    let mut group: Vec<u8> = [0u16, 1, images.len() as u16].iter().flat_map(|value| value.to_le_bytes()).collect();
    for (image, size) in images.iter().zip(ICON_SIZES) {
        group.extend_from_slice(&[size as u8, size as u8, 0, 0]);
        group.extend_from_slice(&1u16.to_le_bytes());
        group.extend_from_slice(&32u16.to_le_bytes());
        group.extend_from_slice(&(image.data.len() as u32).to_le_bytes());
        group.extend_from_slice(&(image.id as u16).to_le_bytes());
    }
    let mut resources = images;
    resources.push(Resource { kind: RT_GROUP_ICON, id: 1, data: group });
    resources
}

/// A 32-bit icon image: the bitmap header, the pixels from the bottom row up, and an empty mask.
/// The meter shows 25% system time and 35% user time.
fn icon_image(size: i32) -> Vec<u8> {
    let inner = size - 2 * meter_pixels::bevel_width(size);
    let rows = |percent: i32| inner * percent / 100;
    let mut pixels = vec![0u32; (size * size) as usize];
    meter_pixels::paint_meter(&mut pixels, size, rows(25), rows(35), true);

    let mut out = Vec::new();
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(&(2 * size).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&[0u8; 24]);
    for row in pixels.chunks(size as usize).rev() {
        out.extend(row.iter().flat_map(|pixel| pixel.to_le_bytes()));
    }
    let mask_stride = (size as usize).div_ceil(32) * 4;
    out.resize(out.len() + mask_stride * size as usize, 0);
    out
}

fn package_version() -> [u16; 4] {
    let part = |name: &str| env::var(name).ok().and_then(|value| value.parse().ok()).unwrap_or(0);
    [part("CARGO_PKG_VERSION_MAJOR"), part("CARGO_PKG_VERSION_MINOR"), part("CARGO_PKG_VERSION_PATCH"), 0]
}

fn version_info() -> Vec<u8> {
    let version = package_version();
    let file_version = format!("{}.{}.{}.{}", version[0], version[1], version[2], version[3]);
    let product_version = env::var("CARGO_PKG_VERSION").unwrap_or_default();
    let authors = env::var("CARGO_PKG_AUTHORS").unwrap_or_default().replace(':', ", ");
    let copyright = format!("Copyright \u{A9} {COPYRIGHT_YEAR} {authors}");
    let strings: Vec<Vec<u8>> = [
        ("CompanyName", authors.as_str()),
        ("FileDescription", PRODUCT_NAME),
        ("FileVersion", file_version.as_str()),
        ("InternalName", "perftray"),
        ("LegalCopyright", copyright.as_str()),
        ("OriginalFilename", "perftray.exe"),
        ("ProductName", PRODUCT_NAME),
        ("ProductVersion", product_version.as_str()),
    ]
    .into_iter()
    .map(|(key, value)| block(key, Value::Text(value), &[]))
    .collect();
    let table_key = format!("{LANGUAGE_EN_US:04X}{CODE_PAGE_UNICODE:04X}");
    let string_table = block(&table_key, Value::None, &strings);
    let string_file_info = block("StringFileInfo", Value::None, &[string_table]);
    let translation = [LANGUAGE_EN_US.to_le_bytes(), CODE_PAGE_UNICODE.to_le_bytes()].concat();
    let var = block("Translation", Value::Binary(&translation), &[]);
    let var_file_info = block("VarFileInfo", Value::None, &[var]);
    block("VS_VERSION_INFO", Value::Binary(&fixed_file_info(version)), &[string_file_info, var_file_info])
}

/// VS_FIXEDFILEINFO for an application with no flags.
fn fixed_file_info(version: [u16; 4]) -> Vec<u8> {
    let most = u32::from(version[0]) << 16 | u32::from(version[1]);
    let least = u32::from(version[2]) << 16 | u32::from(version[3]);
    const SIGNATURE: u32 = 0xFEEF_04BD;
    const STRUCT_VERSION: u32 = 0x0001_0000;
    const FLAGS_MASK: u32 = 0x3F;
    const OS_NT_WINDOWS32: u32 = 0x0004_0004;
    const FILE_TYPE_APP: u32 = 1;
    [SIGNATURE, STRUCT_VERSION, most, least, most, least, FLAGS_MASK, 0, OS_NT_WINDOWS32, FILE_TYPE_APP, 0, 0, 0]
        .iter()
        .flat_map(|field| field.to_le_bytes())
        .collect()
}

enum Value<'a> {
    None,
    Text(&'a str),
    Binary(&'a [u8]),
}

/// One version resource block: length, value length, type, key, value and children, each part
/// aligned to 32 bits. The length excludes the padding after the last part.
fn block(key: &str, value: Value, children: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![0u8; 6];
    push_utf16z(&mut out, key);
    align_to_4(&mut out);
    let (value_length, is_text) = match value {
        Value::None => (0, true),
        Value::Text(text) => (push_utf16z(&mut out, text), true),
        Value::Binary(bytes) => {
            out.extend_from_slice(bytes);
            (bytes.len(), false)
        }
    };
    for child in children {
        align_to_4(&mut out);
        out.extend_from_slice(child);
    }
    let length = out.len();
    write_u16(&mut out, 0, length);
    write_u16(&mut out, 2, value_length);
    write_u16(&mut out, 4, usize::from(is_text));
    out
}

/// Appends NUL-terminated UTF-16 text and returns its length in 16-bit units, NUL included.
fn push_utf16z(out: &mut Vec<u8>, text: &str) -> usize {
    let units: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    out.extend(units.iter().flat_map(|unit| unit.to_le_bytes()));
    units.len()
}

fn align_to_4(out: &mut Vec<u8>) {
    out.resize(out.len().next_multiple_of(4), 0);
}

fn write_u16(out: &mut [u8], at: usize, value: usize) {
    let value = u16::try_from(value).expect("a version resource block is shorter than 64 KiB");
    out[at..at + 2].copy_from_slice(&value.to_le_bytes());
}

/// A COFF object for x64 with one `.rsrc` section: the resource directory tree (type, then id,
/// then language), one data entry for each resource, and the resource data.
fn resource_object(resources: &[Resource]) -> Vec<u8> {
    const SUBDIRECTORY: u32 = 0x8000_0000;
    let directory_size = |entries: usize| 16 + 8 * entries;
    let mut kinds: Vec<u32> = resources.iter().map(|resource| resource.kind).collect();
    kinds.sort_unstable();
    kinds.dedup();
    let of_kind = |kind: u32| {
        let mut items: Vec<&Resource> = resources.iter().filter(|resource| resource.kind == kind).collect();
        items.sort_by_key(|resource| resource.id);
        items
    };
    let ordered: Vec<&Resource> = kinds.iter().flat_map(|&kind| of_kind(kind)).collect();

    let mut offset = directory_size(kinds.len());
    let kind_offsets: Vec<usize> = kinds.iter().map(|&kind| next(&mut offset, directory_size(of_kind(kind).len()))).collect();
    let language_offsets: Vec<usize> = ordered.iter().map(|_| next(&mut offset, directory_size(1))).collect();
    let entry_offsets: Vec<usize> = ordered.iter().map(|_| next(&mut offset, 16)).collect();
    let data_offsets: Vec<usize> = ordered
        .iter()
        .map(|resource| {
            offset = offset.next_multiple_of(8);
            next(&mut offset, resource.data.len())
        })
        .collect();

    let mut section = Vec::new();
    push_directory_header(&mut section, kinds.len());
    for (&kind, &kind_offset) in kinds.iter().zip(&kind_offsets) {
        push_entry(&mut section, kind, SUBDIRECTORY | kind_offset as u32);
    }
    let mut language_offset = language_offsets.iter();
    for &kind in &kinds {
        let items = of_kind(kind);
        push_directory_header(&mut section, items.len());
        for item in items {
            let target = *language_offset.next().expect("one language directory per resource");
            push_entry(&mut section, item.id, SUBDIRECTORY | target as u32);
        }
    }
    assert_eq!(section.len(), language_offsets[0], "the directory layout must match its offsets");
    for &entry_offset in &entry_offsets {
        push_directory_header(&mut section, 1);
        push_entry(&mut section, u32::from(LANGUAGE_EN_US), entry_offset as u32);
    }
    assert_eq!(section.len(), entry_offsets[0], "the directory layout must match its offsets");
    for (resource, &data_offset) in ordered.iter().zip(&data_offsets) {
        for field in [data_offset as u32, resource.data.len() as u32, 0, 0] {
            section.extend_from_slice(&field.to_le_bytes());
        }
    }
    for (resource, &data_offset) in ordered.iter().zip(&data_offsets) {
        section.resize(data_offset, 0);
        section.extend_from_slice(&resource.data);
    }
    align_to_4(&mut section);

    let rva_fields: Vec<u32> = entry_offsets.iter().map(|&entry_offset| entry_offset as u32).collect();
    coff_object(&section, &rva_fields)
}

/// Returns `offset` and moves it on by `size`.
fn next(offset: &mut usize, size: usize) -> usize {
    let start = *offset;
    *offset += size;
    start
}

fn push_directory_header(out: &mut Vec<u8>, id_entries: usize) {
    out.extend_from_slice(&[0u8; 12]);
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(id_entries as u16).to_le_bytes());
}

fn push_entry(out: &mut Vec<u8>, id: u32, offset: u32) {
    out.extend_from_slice(&id.to_le_bytes());
    out.extend_from_slice(&offset.to_le_bytes());
}

/// Wraps `section` in a COFF object. One relocation for each field in `rva_fields` turns a section
/// offset into an image-relative address, which is what a resource data entry holds.
fn coff_object(section: &[u8], rva_fields: &[u32]) -> Vec<u8> {
    const MACHINE_AMD64: u16 = 0x8664;
    const HEADER_SIZE: u32 = 20;
    const SECTION_HEADER_SIZE: u32 = 40;
    const RELOCATION_SIZE: u32 = 10;
    const REL_AMD64_ADDR32NB: u16 = 0x0003;
    const SECTION_FLAGS: u32 = 0x0000_0040 | 0x0030_0000 | 0x4000_0000;
    const STORAGE_CLASS_STATIC: u8 = 3;

    let raw_data = HEADER_SIZE + SECTION_HEADER_SIZE;
    let relocations = raw_data + section.len() as u32;
    let symbols = relocations + RELOCATION_SIZE * rva_fields.len() as u32;

    let mut out = Vec::new();
    out.extend_from_slice(&MACHINE_AMD64.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&symbols.to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());

    out.extend_from_slice(b".rsrc\0\0\0");
    for field in [0, 0, section.len() as u32, raw_data, relocations, 0] {
        out.extend_from_slice(&field.to_le_bytes());
    }
    out.extend_from_slice(&(rva_fields.len() as u16).to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&SECTION_FLAGS.to_le_bytes());

    out.extend_from_slice(section);

    for rva_field in rva_fields {
        out.extend_from_slice(&rva_field.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&REL_AMD64_ADDR32NB.to_le_bytes());
    }

    out.extend_from_slice(b".rsrc\0\0\0");
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&1i16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.push(STORAGE_CLASS_STATIC);
    out.push(0);

    out.extend_from_slice(&4u32.to_le_bytes());
    out
}
