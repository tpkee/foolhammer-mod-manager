//! Feral's registry-style preferences file:
//!
//! ```xml
//! <?xml version="1.0" encoding="UTF-8"?>
//! <registry>
//!     <key name="HKEY_CURRENT_USER">
//!         <key name="Software">
//!             <value name="Foo" type="integer">1</value>
//!         </key>
//!     </key>
//! </registry>
//! ```
//!
//! Read and written with quick-xml's serde support.

use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Deserialize, Serialize)]
pub struct Registry {
    #[serde(rename = "$value", default)]
    children: Vec<Node>,
}

#[derive(Debug, Deserialize, Serialize)]
enum Node {
    #[serde(rename = "key")]
    Key(Key),
    #[serde(rename = "value")]
    Value(Value),
}

#[derive(Debug, Deserialize, Serialize)]
struct Key {
    #[serde(rename = "@name")]
    name: String,
    #[serde(rename = "$value", default)]
    children: Vec<Node>,
}

#[derive(Debug, Deserialize, Serialize)]
struct Value {
    #[serde(rename = "@name")]
    name: String,
    #[serde(rename = "@type", default, skip_serializing_if = "Option::is_none")]
    ty: Option<String>,
    #[serde(rename = "$text", default)]
    data: String,
}

impl Registry {
    pub fn parse(xml: &str) -> Result<Self, quick_xml::DeError> {
        if xml.trim().is_empty() {
            return Ok(Self::default());
        }
        quick_xml::de::from_str(xml)
    }

    /// The `(type, data)` of `name` under the key at `path`, if set.
    pub fn get(&self, path: &[&str], name: &str) -> Option<(Option<String>, String)> {
        let mut children = &self.children;
        for segment in path {
            children = children.iter().find_map(|node| match node {
                Node::Key(k) if k.name == *segment => Some(&k.children),
                _ => None,
            })?;
        }
        children.iter().find_map(|node| match node {
            Node::Value(v) if v.name == name => Some((v.ty.clone(), v.data.clone())),
            _ => None,
        })
    }

    /// Put back a value read with [`Registry::get`], or remove it if it wasn't set.
    pub fn restore(
        &mut self,
        path: &[&str],
        name: &str,
        original: Option<(Option<String>, String)>,
    ) {
        match original {
            Some((ty, data)) => self.set(path, name, ty, data),
            None => {
                let children = path.iter().fold(&mut self.children, |children, segment| {
                    &mut child_key(children, segment).children
                });
                children.retain(|node| !matches!(node, Node::Value(v) if v.name == name));
            }
        }
    }

    pub fn set_integer(&mut self, path: &[&str], name: &str, value: i64) {
        self.set(path, name, Some("integer".into()), value.to_string());
    }

    pub fn set_string(&mut self, path: &[&str], name: &str, value: &str) {
        self.set(path, name, Some("string".into()), value.to_string());
    }

    /// Set `name` under the key at `path`, creating keys and the value as needed.
    fn set(&mut self, path: &[&str], name: &str, ty: Option<String>, data: String) {
        let children = path.iter().fold(&mut self.children, |children, segment| {
            &mut child_key(children, segment).children
        });

        let existing = children.iter_mut().find_map(|node| match node {
            Node::Value(v) if v.name == name => Some(v),
            _ => None,
        });
        match existing {
            Some(v) => {
                v.ty = ty;
                v.data = data;
            }
            None => children.push(Node::Value(Value {
                name: name.to_string(),
                ty,
                data,
            })),
        }
    }

    pub fn to_xml(&self) -> Result<String, quick_xml::SeError> {
        let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
        let mut ser = quick_xml::se::Serializer::with_root(&mut xml, Some("registry"))?;
        ser.indent(' ', 4).expand_empty_elements(true);
        self.serialize(ser)?;
        xml.push('\n');
        Ok(xml)
    }
}

/// The direct child key called `name`, created at the end if missing.
fn child_key<'a>(children: &'a mut Vec<Node>, name: &str) -> &'a mut Key {
    let index = match children
        .iter()
        .position(|node| matches!(node, Node::Key(k) if k.name == name))
    {
        Some(i) => i,
        None => {
            children.push(Node::Key(Key {
                name: name.to_string(),
                children: Vec::new(),
            }));
            children.len() - 1
        }
    };
    match &mut children[index] {
        Node::Key(key) => key,
        Node::Value(_) => unreachable!(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<registry>
    <key name="HKEY_CLASSES_ROOT">
    </key>
    <key name="HKEY_CURRENT_USER">
        <key name="Software">
            <key name="Feral Interactive">
                <key name="Game">
                    <key name="Setup">
                        <value name="GameOptionsDialogShouldShow" type="integer">1</value>
                        <key name="GPU">
                            <value name="QuitIntentional" type="integer">7</value>
                        </key>
                        <value name="Scale" type="double">1.5</value>
                    </key>
                </key>
            </key>
            <key name="MacDoze">
                <key name="Config">
                    <value name="ExtraCommandLine" type="string"></value>
                    <value name="ExtraCommandLineEnabled" type="integer">0</value>
                    <value name="WinLANGID" type="binary">0904</value>
                    <value name="Path" type="string">C:\Program Files\x &amp; "y"</value>
                </key>
            </key>
        </key>
    </key>
</registry>
"#;

    const SETUP: [&str; 5] = [
        "HKEY_CURRENT_USER",
        "Software",
        "Feral Interactive",
        "Game",
        "Setup",
    ];
    const DOZE: [&str; 4] = ["HKEY_CURRENT_USER", "Software", "MacDoze", "Config"];
    const MONITOR: [&str; 4] = ["HKEY_CURRENT_USER", "Software", "SystemMonitor", "Config"];

    #[test]
    fn round_trip_keeps_everything() {
        let xml = Registry::parse(SAMPLE).unwrap().to_xml().unwrap();
        assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<registry>"));
        assert!(xml.contains(r#"<value name="Scale" type="double">1.5</value>"#));
        assert!(xml.contains(r#"<value name="ExtraCommandLine" type="string"></value>"#));
        assert!(xml.contains(r#"C:\Program Files\x &amp; "y"</value>"#));
        assert_eq!(Registry::parse(&xml).unwrap().to_xml().unwrap(), xml);
    }

    #[test]
    fn replaces_existing_values() {
        let mut reg = Registry::parse(SAMPLE).unwrap();
        reg.set_integer(&SETUP, "GameOptionsDialogShouldShow", 0);
        reg.set_string(&DOZE, "ExtraCommandLine", r#"mod "a & b.pack";"#);
        reg.set_integer(&DOZE, "ExtraCommandLineEnabled", 1);
        let xml = reg.to_xml().unwrap();

        assert!(
            xml.contains(r#"<value name="GameOptionsDialogShouldShow" type="integer">0</value>"#)
        );
        assert!(xml.contains(
            r#"<value name="ExtraCommandLine" type="string">mod "a &amp; b.pack";</value>"#
        ));
        assert!(xml.contains(r#"<value name="ExtraCommandLineEnabled" type="integer">1</value>"#));
    }

    #[test]
    fn does_not_touch_same_name_in_child_key() {
        let mut reg = Registry::parse(SAMPLE).unwrap();
        reg.set_integer(&MONITOR, "QuitIntentional", 1);
        let once = reg.to_xml().unwrap();

        assert!(once.contains(r#"<value name="QuitIntentional" type="integer">7</value>"#));
        let monitor_at = once.find(r#"<key name="SystemMonitor">"#).unwrap();
        let value_at = once
            .find(r#"<value name="QuitIntentional" type="integer">1</value>"#)
            .unwrap();
        assert!(value_at > monitor_at);

        // Setting it again must not duplicate anything.
        reg.set_integer(&MONITOR, "QuitIntentional", 1);
        assert_eq!(reg.to_xml().unwrap(), once);
    }

    #[test]
    fn empty_file_parses_as_empty_registry() {
        let reg = Registry::parse("  \n").unwrap();
        assert!(reg.get(&DOZE, "ExtraCommandLine").is_none());
    }

    #[test]
    fn restore_puts_back_or_removes() {
        let mut reg = Registry::parse(SAMPLE).unwrap();
        let before = reg.to_xml().unwrap();
        let enabled = reg.get(&DOZE, "ExtraCommandLineEnabled");
        let quit = reg.get(&MONITOR, "QuitIntentional");
        assert!(quit.is_none());

        reg.set_integer(&DOZE, "ExtraCommandLineEnabled", 1);
        reg.set_integer(&MONITOR, "QuitIntentional", 1);
        reg.restore(&DOZE, "ExtraCommandLineEnabled", enabled);
        reg.restore(&MONITOR, "QuitIntentional", quit);

        let after = reg.to_xml().unwrap();
        assert!(
            after.contains(r#"<value name="ExtraCommandLineEnabled" type="integer">0</value>"#)
        );
        assert!(!after.contains(r#"<value name="QuitIntentional" type="integer">1</value>"#));
        assert_eq!(
            after.matches("<value ").count(),
            before.matches("<value ").count()
        );
    }

    #[test]
    fn builds_from_empty_registry() {
        let mut reg = Registry::default();
        reg.set_integer(&DOZE, "ExtraCommandLineEnabled", 1);
        reg.set_string(&DOZE, "ExtraCommandLine", "mod \"x.pack\";");
        let xml = reg.to_xml().unwrap();

        assert_eq!(Registry::parse(&xml).unwrap().to_xml().unwrap(), xml);
        assert_eq!(xml.matches("<key name=\"MacDoze\">").count(), 1);
        assert!(
            xml.contains(r#"<value name="ExtraCommandLine" type="string">mod "x.pack";</value>"#)
        );
    }
}
