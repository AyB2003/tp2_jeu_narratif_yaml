struct Scene {
    id: String,
    title: String,
    text: String,
    choices : Vec<
}

struct Scenario {
    start_scene: String,
    initial_hp: i32,
    scenes: Vec<Scene>,
}

struct choice {
    label: String,
    next: String,
}

// start_scene: entrance
// initial_hp: 10

// scenes:
//   - id: entrance
//     title: Porte Principale
//     text: La pluie frappe les vitres. Devant vous, le complexe est ouvert.
//     choices:
//       - label: Entrer dans le hall
//         next: hall
//       - label: Renoncer et partir dans la rue
//         next: street

//   - id: hall
//     title: Hall Central
//     text: Un ecran clignote. Trois couloirs sont accessibles.
//     choices:
//       - label: Fouiller le local de stockage
//         next: storage
//       - label: Monter au laboratoire
//         next: laboratory
//       - label: Forcer l'acces au toit
//         next: roof
//         required_item: badge
