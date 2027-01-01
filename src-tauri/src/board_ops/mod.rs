mod inspect;
mod mutate;

pub use inspect::*;
pub use mutate::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_ops_add_connect_update_remove_and_summarize_strokes() {
        let initial = r#"{"v":1,"title":"Arch","viewport":{"x":10,"y":20,"zoom":1.2},"elements":{"s1":{"id":"s1","type":"stroke","z":"a0","x":0,"y":0,"w":10,"h":10,"points":[1,2,0.5,3,4,0.5],"size":2,"sim":true}}}"#;
        let ops = vec![
            BoardMutationOp::AddCard {
                id: Some("c1".to_string()),
                text: "API".to_string(),
                group_id: None,
                x: Some(0.0),
                y: Some(0.0),
                w: None,
                h: None,
                variant: Some("sticky".to_string()),
                color: Some("yellow".to_string()),
                label: None,
            },
            BoardMutationOp::AddCard {
                id: Some("c2".to_string()),
                text: "DB".to_string(),
                group_id: None,
                x: Some(300.0),
                y: Some(0.0),
                w: None,
                h: None,
                variant: None,
                color: Some("blue".to_string()),
                label: None,
            },
            BoardMutationOp::Connect {
                id: Some("e1".to_string()),
                from_id: "c1".to_string(),
                from_side: None,
                to_id: "c2".to_string(),
                to_side: None,
                label: Some("queries".to_string()),
                color: None,
            },
        ];

        let (updated, ids) = apply_board_ops(initial, "Arch", 1, &ops).expect("apply ops");
        assert_eq!(ids, vec!["c1", "c2", "e1"]);

        let summary = inspect_board_summary(&updated, "Arch", 1).expect("inspect");
        assert_eq!(summary.cards.len(), 2);
        assert_eq!(summary.edges.len(), 1);
        assert_eq!(summary.stroke_count, 1);

        let (after_rm, _) = apply_board_ops(
            &updated,
            "Arch",
            1,
            &[BoardMutationOp::RemoveEl {
                id: "c1".to_string(),
            }],
        )
        .expect("remove c1");
        let summary2 = inspect_board_summary(&after_rm, "Arch", 1).expect("inspect after rm");
        assert_eq!(summary2.cards.len(), 1);
        assert_eq!(summary2.edges.len(), 0);
    }

    #[test]
    fn board_ops_auto_layout_avoids_overlaps_on_omitted_coords() {
        let ops = vec![
            BoardMutationOp::AddCard {
                id: Some("a1".to_string()),
                text: "One".to_string(),
                group_id: None,
                x: None,
                y: None,
                w: None,
                h: None,
                variant: None,
                color: None,
                label: None,
            },
            BoardMutationOp::AddCard {
                id: Some("a2".to_string()),
                text: "Two".to_string(),
                group_id: None,
                x: None,
                y: None,
                w: None,
                h: None,
                variant: None,
                color: None,
                label: None,
            },
            BoardMutationOp::AddCard {
                id: Some("a3".to_string()),
                text: "Three".to_string(),
                group_id: None,
                x: None,
                y: None,
                w: None,
                h: None,
                variant: None,
                color: None,
                label: None,
            },
            BoardMutationOp::AddCard {
                id: Some("a4".to_string()),
                text: "Four".to_string(),
                group_id: None,
                x: None,
                y: None,
                w: None,
                h: None,
                variant: None,
                color: None,
                label: None,
            },
            BoardMutationOp::AddRef {
                id: Some("r1".to_string()),
                object_id: "00000000-0000-4000-8000-000000000001".to_string(),
                group_id: None,
                x: None,
                y: None,
                w: None,
                h: None,
                color: None,
            },
        ];

        let (doc, _) = apply_board_ops("", "Auto", 1, &ops).expect("apply auto ops");
        let summary = inspect_board_summary(&doc, "Auto", 1).expect("inspect");
        let mut rects = Vec::new();
        for item in summary.cards.iter().chain(summary.object_refs.iter()) {
            rects.push((
                item["x"].as_f64().unwrap(),
                item["y"].as_f64().unwrap(),
                item["w"].as_f64().unwrap(),
                item["h"].as_f64().unwrap(),
            ));
        }
        assert_eq!(rects.len(), 5);
        for i in 0..rects.len() {
            for j in (i + 1)..rects.len() {
                assert!(
                    !rects_overlap(rects[i], rects[j]),
                    "rects {:?} and {:?} overlap",
                    rects[i],
                    rects[j]
                );
            }
        }
        // Fourth card wraps onto row 2.
        assert_eq!(rects[0].0, rects[3].0);
        assert!(rects[3].1 > rects[0].1);
    }

    #[test]
    fn board_ops_group_auto_flow_and_child_auto_grow() {
        let ops = vec![
            BoardMutationOp::AddGroup {
                id: Some("g1".to_string()),
                label: "Auth".to_string(),
                x: None,
                y: None,
                w: None,
                h: None,
                color: Some("blue".to_string()),
            },
            BoardMutationOp::AddGroup {
                id: Some("g2".to_string()),
                label: "Data".to_string(),
                x: None,
                y: None,
                w: None,
                h: None,
                color: Some("green".to_string()),
            },
            BoardMutationOp::AddCard {
                id: Some("c1".to_string()),
                text: "Login".to_string(),
                group_id: Some("g1".to_string()),
                x: None,
                y: None,
                w: None,
                h: None,
                variant: None,
                color: None,
                label: None,
            },
            BoardMutationOp::AddCard {
                id: Some("c2".to_string()),
                text: "Session".to_string(),
                group_id: Some("g1".to_string()),
                x: None,
                y: None,
                w: None,
                h: None,
                variant: None,
                color: None,
                label: None,
            },
            BoardMutationOp::AddCard {
                id: Some("c3".to_string()),
                text: "Refresh Token".to_string(),
                group_id: Some("g1".to_string()),
                x: None,
                y: None,
                w: None,
                h: None,
                variant: None,
                color: None,
                label: None,
            },
        ];

        let (doc, _) = apply_board_ops("", "Arch", 1, &ops).expect("apply group ops");
        let summary = inspect_board_summary(&doc, "Arch", 1).expect("inspect");
        let g1 = summary.groups.iter().find(|g| g["id"] == "g1").unwrap();
        let g2 = summary.groups.iter().find(|g| g["id"] == "g2").unwrap();
        assert!(g2["x"].as_f64().unwrap() > g1["x"].as_f64().unwrap() + GROUP_DEFAULT_W - 1.0);
        assert!(
            g1["h"].as_f64().unwrap() > GROUP_DEFAULT_H,
            "group should auto-grow vertically to enclose 3 cards"
        );
        let c1 = summary.cards.iter().find(|c| c["id"] == "c1").unwrap();
        let c2 = summary.cards.iter().find(|c| c["id"] == "c2").unwrap();
        let c3 = summary.cards.iter().find(|c| c["id"] == "c3").unwrap();
        assert!(c1["z"].as_str().unwrap() > g1["z"].as_str().unwrap());
        assert!(c2["y"].as_f64().unwrap() > c1["y"].as_f64().unwrap() + 100.0);
        assert!(
            c3["y"].as_f64().unwrap() + 110.0
                <= g1["y"].as_f64().unwrap() + g1["h"].as_f64().unwrap()
        );
    }
}
