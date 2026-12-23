use handover::snapshot::{Nbt, NbtTag, SlotItem};
use pumpkin_plugin_api::{
    ItemStack,
    common::{NbtEntry, NbtTag as HostTag, NbtTree},
};

pub async fn capture_item(slot: u8, item: ItemStack) -> Result<Option<SlotItem>, String> {
    let tree = item.to_nbt().await?;
    Ok(tree.map(|tree| SlotItem {
        slot,
        item: from_host(tree),
    }))
}

pub fn restore_item(item: &Nbt) -> Option<ItemStack> {
    ItemStack::from_nbt(&to_host(item))
}

fn from_host(tree: NbtTree) -> Nbt {
    Nbt {
        root: tree.root,
        tags: tree.tags.into_iter().map(tag_from_host).collect(),
    }
}

fn tag_from_host(tag: HostTag) -> NbtTag {
    match tag {
        HostTag::Byte(value) => NbtTag::Byte(value),
        HostTag::Short(value) => NbtTag::Short(value),
        HostTag::Int(value) => NbtTag::Int(value),
        HostTag::Long(value) => NbtTag::Long(value),
        HostTag::Float(value) => NbtTag::Float(value),
        HostTag::Double(value) => NbtTag::Double(value),
        HostTag::ByteArray(values) => NbtTag::ByteArray(values),
        HostTag::StringTag(value) => NbtTag::String(value),
        HostTag::ListTag(values) => NbtTag::List(values),
        HostTag::Compound(entries) => NbtTag::Compound(
            entries
                .into_iter()
                .map(|entry| (entry.key, entry.value))
                .collect(),
        ),
        HostTag::IntArray(values) => NbtTag::IntArray(values),
        HostTag::LongArray(values) => NbtTag::LongArray(values),
    }
}

fn to_host(nbt: &Nbt) -> NbtTree {
    NbtTree {
        root: nbt.root,
        tags: nbt.tags.iter().cloned().map(tag_to_host).collect(),
    }
}

fn tag_to_host(tag: NbtTag) -> HostTag {
    match tag {
        NbtTag::Byte(value) => HostTag::Byte(value),
        NbtTag::Short(value) => HostTag::Short(value),
        NbtTag::Int(value) => HostTag::Int(value),
        NbtTag::Long(value) => HostTag::Long(value),
        NbtTag::Float(value) => HostTag::Float(value),
        NbtTag::Double(value) => HostTag::Double(value),
        NbtTag::ByteArray(values) => HostTag::ByteArray(values),
        NbtTag::String(value) => HostTag::StringTag(value),
        NbtTag::List(values) => HostTag::ListTag(values),
        NbtTag::Compound(entries) => HostTag::Compound(
            entries
                .into_iter()
                .map(|(key, value)| NbtEntry { key, value })
                .collect(),
        ),
        NbtTag::IntArray(values) => HostTag::IntArray(values),
        NbtTag::LongArray(values) => HostTag::LongArray(values),
    }
}
