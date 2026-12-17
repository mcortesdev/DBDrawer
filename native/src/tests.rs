use super::model::*;
use super::storage;
fn example() -> Project {
    Project::parse(include_str!("../tienda_online.dbdrawer")).unwrap()
}

#[test]
fn roundtrip() {
    let mut p = example();
    assert_eq!((p.tables.len(), p.refs.len(), p.programs.len()), (6, 5, 3));
    p.tables[0]
        .extra
        .insert("custom".into(), serde_json::json!({"source":"legacy"}));
    let raw = serde_json::to_string(&p).unwrap();
    let q = Project::parse(&raw).unwrap();
    assert_eq!(q.tables[0].extra, p.tables[0].extra);
    assert_eq!(q.scene(true, true).cards.len(), 9);
}
#[test]
fn junction() {
    let mut p = example();
    let ids: Vec<_> = p
        .tables
        .iter()
        .filter_map(|t| t.cols.iter().find(|c| t.simple(c)))
        .take(2)
        .map(|c| c.id.clone())
        .collect();
    let r = Link {
        id: uid(),
        from: ids[0].clone(),
        to: ids[1].clone(),
        kind: "N:M".into(),
        ..Default::default()
    };
    // Los proyectos antiguos podían guardar el enlace N:M directamente.
    let mut legacy = p.clone();
    legacy.refs.push(r.clone());
    let migrated = Project::parse(&serde_json::to_string(&legacy).unwrap()).unwrap();
    migrated.validate().unwrap();
    assert_eq!(migrated.tables.len(), p.tables.len() + 1);
    assert_eq!(migrated.refs.len(), p.refs.len() + 2);
    assert!(migrated.refs.iter().all(|link| link.kind != "N:M"));

    p.connect(r.clone()).unwrap();
    p.validate().unwrap();
    assert_eq!(p.refs.len(), 7);
    assert!(p.tables.last().unwrap().junction);
    assert!(p.connect(r).is_err());
}
#[test]
fn invalid_input() {
    let mut p = example();
    p.tables[0].cols[0].ty = "int) DROP TABLE (".into();
    assert!(p.validate().is_err());
    let mut p = example();
    p.refs[0].to = uid();
    assert!(p.validate().is_err());
}
#[test]
fn external_change() {
    let dir = tempfile::tempdir().unwrap();
    let f = dir.path().join("test.dbdrawer");
    storage::write(&f, b"a", None).unwrap();
    storage::write(&f, b"b", Some(b"a")).unwrap();
    assert!(storage::write(&f, b"c", Some(b"a")).is_err());
    assert!(storage::write(&f, b"c", None).is_err());
    assert_eq!(std::fs::read(&f).unwrap(), b"b");
}
#[test]
fn large_diagram() {
    let mut p = Project::new("large", "PostgreSQL");
    for i in 0..500 {
        let cols: Vec<_> = (0..5)
            .map(|j| Column::new(&format!("field_{j}"), "int", j == 0))
            .collect();
        if let Some(last) = p.tables.last() {
            p.refs.push(Link {
                id: uid(),
                from: cols[1].id.clone(),
                to: last.cols[0].id.clone(),
                kind: "1:N".into(),
                ..Default::default()
            })
        }
        p.tables.push(Table {
            id: uid(),
            name: format!("table_{i}"),
            cols,
            color: COLORS[0].into(),
            ..Default::default()
        });
    }
    p.validate().unwrap();
    p.arrange();
    let s = p.scene(true, true);
    assert_eq!((s.cards.len(), s.routes.len()), (500, 499));
    for (i, (_, rect)) in s.cards.iter().enumerate() {
        assert!(
            s.cards[..i]
                .iter()
                .all(|(_, other)| !rect.intersects(*other))
        )
    }
}

#[test]
fn tabs_keep_files_and_history() {
    use super::*;
    let ctx = Context::default();
    let logo = ctx.load_texture("logo", ColorImage::filled([1, 1], TEXT), Default::default());
    let dir = tempfile::tempdir().unwrap();
    let second = tempfile::tempdir().unwrap();
    let path = second.path().join("shop.dbdrawer");
    fs::write(&path, include_str!("../tienda_online.dbdrawer")).unwrap();
    fs::write(second.path().join("other.sql"), "").unwrap();
    let mut prefs = Prefs::default();
    prefs.folders = vec![dir.path().join("missing"), dir.path().to_owned()];
    let mut app = Drawer::new(logo, prefs);
    app.load(Project::new("first", "MySQL"), None);
    assert_eq!(app.project_dir(), Some(dir.path()));
    let old = app.db.clone();
    app.db.name = "edited".into();
    app.commit(old);
    app.zoom = 1.4;
    app.open(path.clone()).unwrap();
    assert_eq!(app.project_dir(), Some(second.path()));
    assert!(app.past.is_empty() && !app.changed && app.unsaved());
    app.refresh_files();
    assert_eq!(app.projects, vec![path.clone()]);
    app.switch_tab(0);
    assert_eq!(app.zoom, 1.4);
    assert_eq!(app.db.name, "edited");
    app.history(false);
    assert_eq!(app.db.name, "first");
    app.open(path).unwrap();
    assert_eq!(app.tabs.len(), 2);
    assert_eq!(app.active, 1);
    app.close_tab();
    assert_eq!(app.active, 0);
    assert!(app.changed && app.source.is_none());
    app.close_tab();
    assert!(app.home && app.tabs.is_empty() && !app.unsaved());
}
