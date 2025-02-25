
#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use crate::resource;

    #[test]
    fn test_parse_lights_with_state_error() {
        let lights_str = r#"{
  "7": {
    "state": {
      "on": false,
      "bri": 175,
      "ct": 370,
      "alert": "select",
      "colormode": "ct",
      "mode": "homeautomation",
      "reachable": true
    },
    "swupdate": {
      "state": "noupdates",
      "lastinstall": "2024-05-29T12:27:48"
    },
    "type": "Color temperature light",
    "name": "lampa",
    "modelid": "LTW012",
    "manufacturername": "Signify Netherlands B.V.",
    "productname": "Hue ambiance candle",
    "capabilities": {
      "certified": true,
      "control": {
        "mindimlevel": 2000,
        "maxlumen": 450,
        "ct": {
          "min": 153,
          "max": 454
        }
      },
      "streaming": {
        "renderer": false,
        "proxy": false
      }
    },
    "config": {
      "archetype": "tableshade",
      "function": "mixed",
      "direction": "omnidirectional",
      "startup": {
        "mode": "powerfail",
        "configured": true
      }
    },
    "uniqueid": "00:17:88:01:02:f1:e3:09-0b",
    "swversion": "1.116.3",
    "swconfigid": "2A8902FD",
    "productid": "Philips-LTW012-1-E14CTv1"
  },
  "8": {
    "state": {
      "on": true,
      "bri": 254,
      "alert": "select",
      "mode": "homeautomation",
      "reachable": false
    },
    "swupdate": {
      "state": "error",
      "lastinstall": "2025-02-24T17:31:26"
    },
    "type": "Dimmable light",
    "name": "Lutr",
    "modelid": "LWA021",
    "manufacturername": "Signify Netherlands B.V.",
    "productname": "Hue filament bulb",
    "capabilities": {
      "certified": true,
      "control": {
        "mindimlevel": 2000,
        "maxlumen": 550
      },
      "streaming": {
        "renderer": false,
        "proxy": false
      }
    },
    "config": {
      "archetype": "vintagebulb",
      "function": "mixed",
      "direction": "omnidirectional",
      "startup": {
        "mode": "safety",
        "configured": true
      }
    },
    "uniqueid": "00:17:88:01:0d:be:c2:35-0b",
    "swversion": "1.122.2",
    "swconfigid": "96655DD6",
    "productid": "Philips-LWA021-1-A60CFDLv2"
  }
}"#;
        let lights: HashMap<String, resource::Light> = serde_json::from_str(lights_str).unwrap();
        assert!(!lights.is_empty())
    }
}