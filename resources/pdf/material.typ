#let data = json("data.json")

#let ink = rgb("#242424")
#let muted = rgb("#656565")
#let line-color = rgb("#dadada")
#let blue = rgb("#0150fe")
#let green = rgb("#0e8a60")

#set document(title: "Materi " + data.title, author: "Mekara")
#set text(font: "Outfit", size: 10.5pt, fill: ink, lang: "id")
#set par(leading: 0.75em, spacing: 0.9em)
#show math.equation: set text(size: 1.08em)
#show math.frac: math.display
#set page(
  paper: "a4",
  margin: (x: 2cm, top: 2.2cm, bottom: 2cm),
  header: context if counter(page).get().first() > 1 {
    set text(size: 8.5pt, fill: muted)
    grid(columns: (1fr, auto), data.title, [Mekara SNBT])
    v(-4pt)
    line(length: 100%, stroke: 0.5pt + line-color)
  },
  footer: context {
    set text(size: 8.5pt, fill: muted)
    align(center, counter(page).display("1 / 1", both: true))
  },
)

#let inline(parts) = for part in parts {
  if "math" in part {
    math.equation(eval(part.math, mode: "math"))
  } else {
    part.text.split("\n").map(line => [#line]).join(linebreak())
  }
}

#let rich(blocks) = for item in blocks {
  if "rows" in item {
    let columns = calc.max(..item.rows.map(row => row.len()))
    block(table(
      columns: columns,
      inset: (x: 9pt, y: 6pt),
      stroke: 0.6pt + rgb("#b7b7b7"),
      fill: (_, y) => if y == 0 { rgb("#f1f1f1") } else { white },
      ..item.rows.enumerate().map(((y, row)) => (
        range(columns).map(x => {
          let cell = inline(row.at(x, default: ()))
          if y == 0 { strong(cell) } else { cell }
        })
      )).flatten(),
    ))
  } else {
    block(inline(item.parts))
  }
}

#let note(title, body, accent, tint) = block(
  width: 100%,
  fill: tint,
  stroke: (left: 3pt + accent),
  radius: (right: 5pt),
  inset: (left: 13pt, right: 12pt, y: 11pt),
  {
    block(below: 8pt, sticky: true, text(weight: "semibold", fill: accent, title))
    body
  },
)

#let choice(option) = block(
  width: 100%,
  breakable: false,
  above: 7pt,
  below: 7pt,
  radius: 5pt,
  inset: (x: 10pt, y: 9pt),
  fill: if option.correct { rgb("#e9fbf3") } else { white },
  stroke: if option.correct { 1pt + green } else { 0.6pt + line-color },
  grid(
    columns: (17pt, 1fr),
    column-gutter: 9pt,
    align: (center + horizon, left + horizon),
    circle(
      radius: 8pt,
      inset: 0pt,
      fill: if option.correct { green } else { white },
      stroke: if option.correct { none } else { 0.6pt + rgb("#999999") },
      align(center + horizon, text(
        size: 9pt,
        weight: "semibold",
        fill: if option.correct { white } else { ink },
        option.label,
      )),
    ),
    rich(option.body),
  ),
)

#let judged(statements) = table(
  columns: (auto, 1fr, auto),
  inset: (x: 9pt, y: 7pt),
  align: (center + horizon, left + horizon, center + horizon),
  stroke: 0.6pt + line-color,
  fill: (_, y) => if y == 0 { rgb("#f1f1f1") },
  table.header(strong[No], strong[Pernyataan], strong[Kunci]),
  ..statements.enumerate().map(((index, item)) => (
    str(index + 1),
    rich(item.body),
    if item.correct == true { text(fill: green, weight: "semibold")[Benar] }
    else { text(fill: rgb("#ea1c00"), weight: "semibold")[Salah] },
  )).flatten(),
)

#let question(number, item) = {
  block(width: 100%, below: 13pt, sticky: true, grid(
    columns: (auto, 1fr),
    align: (left + horizon, right + horizon),
    box(fill: blue, radius: 5pt, inset: (x: 11pt, y: 7pt), text(
      fill: white,
      weight: "semibold",
      size: 11pt,
      [Soal #number],
    )),
    text(size: 9pt, fill: muted, item.kind + if item.excluded { " | Dibatalkan" } else { "" }),
  ))
  if item.stimulus.len() > 0 {
    block(width: 100%, fill: rgb("#f6f6f6"), radius: 5pt, inset: 12pt, below: 12pt, rich(item.stimulus))
  }
  if item.image != none {
    block(below: 12pt, layout(size => {
      let picture = image(item.image.image)
      let natural = measure(picture)
      let scale = calc.min(1, size.width / natural.width, 7.5cm / natural.height)
      image(item.image.image, width: natural.width * scale)
    }))
  }
  block(below: 14pt, rich(item.body))
  for option in item.options { choice(option) }
  if item.statements.len() > 0 { judged(item.statements) }

  v(8pt)
  block(
    width: 100%,
    breakable: false,
    fill: green,
    radius: 5pt,
    inset: (x: 13pt, y: 9pt),
    below: 10pt,
    text(fill: white, weight: "semibold")[Kunci Jawaban: #h(4pt) #item.key],
  )
  if item.explanation.len() > 0 {
    note("Pembahasan", rich(item.explanation), blue, rgb("#eef0ff"))
  }
  if item.trick.len() > 0 {
    v(1pt)
    note("Trik Cepat", rich(item.trick), rgb("#846500"), rgb("#fff4d6"))
  }
}

#grid(
  columns: (auto, 1fr),
  column-gutter: 7pt,
  align: horizon,
  image("logo.svg", width: 26pt),
  text(size: 13pt, weight: "semibold")[Mekara #text(fill: blue)[SNBT]],
)
#v(6pt)
#block(below: 13pt, text(size: 22pt, weight: "semibold", data.title))
#text(fill: muted)[
  #data.sections.map(section => section.questions.len()).sum(default: 0) soal, lengkap dengan kunci jawaban, pembahasan, dan trik cepat.
]
#v(12pt)

#for (index, section) in data.sections.enumerate() {
  if index > 0 { pagebreak() }
  block(
    width: 100%,
    below: 20pt,
    sticky: true,
    stroke: (bottom: 1.5pt + ink),
    inset: (bottom: 9pt),
    grid(
      columns: (1fr, auto),
      align: (left + horizon, right + horizon),
      text(size: 15pt, weight: "semibold", section.name),
      text(fill: muted)[#section.questions.len() soal],
    ),
  )
  for (number, item) in section.questions.enumerate() {
    if number > 0 {
      v(22pt)
      line(length: 100%, stroke: (paint: rgb("#b7b7b7"), thickness: 0.8pt, dash: "dashed"))
      v(22pt)
    }
    question(number + 1, item)
  }
}
