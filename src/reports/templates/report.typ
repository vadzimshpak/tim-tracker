#let data = sys.inputs
#let ink = rgb("#172c40")
#let muted = rgb("#556e80")
#let accent = rgb("#007963")
#let tint = rgb("#edf6f4")
#let small(body) = text(size: 8pt, fill: muted, body)
#set document(title: "Work report — " + data.period, author: "TiM")
#set page(paper: "a4", margin: (x: 17mm, y: 19mm), footer: [
  #line(length: 100%, stroke: 0.6pt + tint)
  #small[TiM  /  Work report #h(1fr) #context counter(page).display("1 / 1", both: true)]
])
#set text(font: "Libertinus Serif", size: 11pt, fill: ink)
#set par(leading: 0.55em)
#text(weight: "bold", fill: accent, size: 16pt)[TiM] #h(1fr) #data.period
#v(6mm)
#text(weight: "bold", size: 26pt)[Work report]
#v(1mm)
#text(fill: muted, data.scope)
#if data.conversion != "" [ #linebreak() #small(data.conversion) ]
#if data.snapshot != "" [ #linebreak() #small[Includes running time as of #data.snapshot] ]
#v(4mm)
#let metric(label, value) = [
  #small(label)
  #v(3pt)
  #text(size: 14pt, weight: "bold", fill: accent, value)
]
#block(width: 100%, inset: 12pt, radius: 5pt, fill: tint)[
  #grid(columns: (1fr, 1fr, 1.65fr), gutter: 10pt,
    metric("TOTAL TIME", data.time), metric("TASKS DONE", data.tasks), metric("EARNINGS", data.total))
]
#for chart in data.charts {
  block(width: 100%, breakable: false)[
    *Daily earnings* #h(1fr) #small(chart.label)
    #v(4pt)
    #grid(columns: (1fr,) * chart.bars.len(), gutter: 2pt, align: bottom + center,
      ..chart.bars.enumerate().map(pair => [
        #if pair.last() > 0 {rect(width: 100%, height: calc.max(1pt, 42pt * pair.last()), radius: 1pt, fill: accent)}
        #v(2pt)
        #small(str(pair.first() + 1))
      ]))
  ]
}
#v(3mm)
#text(size: 14pt, weight: "bold")[Task breakdown]
#v(2mm)
#if data.rows.len() == 0 [No time tracked in this period.] else {
  table(
    columns: (1fr, auto, auto, auto),
    align: (left, right, right, right),
    stroke: none, inset: (x: 6pt, y: 7pt),
    fill: (_, y) => if y == 0 {ink} else if calc.even(y) {rgb("#f3f6f8")},
    table.header(..("Task", "Time", "Rate", "Earnings").map(t => text(fill: white, weight: "bold", t))),
    ..data.rows.map(r => (
      [#strong(r.at(0)) #if r.at(1) != " / " [#linebreak() #small(r.at(1))]],
      [#r.at(2)], [#r.at(3)], text(fill: accent, weight: "bold", r.at(4))
    )).flatten()
  )
}
