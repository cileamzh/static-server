fn main() {
    embed_resource::compile("data.rc", embed_resource::NONE)
        .manifest_optional()
        .unwrap();
}
