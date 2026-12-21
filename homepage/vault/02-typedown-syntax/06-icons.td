---
_label: "Icons"
description: "Reference for Typedown's built-in icon module. Use Lucide icons with the _icon field to add page icons in your vault."
_icon: icon.image
---

Icons give your pages visual identity in the sidebar and page header, making it easier to scan a large vault at a glance. Set `_icon` in the frontmatter to any value from the built-in `icon` module, which wraps a curated set of [Lucide](https://lucide.dev) icons.

```yaml
_icon: icon.rocket
```

## Usage

```yaml
---
_type: Article
_icon: icon.rocket
title: "Launch plan"
---
```

The icon appears in the sidebar navigation and the page header.

## Syntax

Icons use dot access on the `icon` module. Only `icon.X` syntax is valid. Raw strings like `_icon: "rocket"` are type errors.

```yaml
_icon: icon.rocket      # correct
_icon: icon.lightbulb   # correct
_icon: "rocket"         # type error
```

## Inline emoji

Icons can also be used inline in markdown content with `:shortcode:` syntax. Known shortcodes render as their Unicode emoji character.

```markdown
Shipped :rocket: the new API - :tada: it works!
```

## Available icons

### Documents

[[[ icon-row {td="document" lucide="file-text"} ]]]
[[[ icon-row {td="page" lucide="file"} ]]]
[[[ icon-row {td="notebook" lucide="notebook"} ]]]
[[[ icon-row {td="article" lucide="newspaper"} ]]]
[[[ icon-row {td="scroll" lucide="scroll"} ]]]
[[[ icon-row {td="book" lucide="book-open"} ]]]
[[[ icon-row {td="book_marked" lucide="book-marked"} ]]]
[[[ icon-row {td="clipboard" lucide="clipboard"} ]]]
[[[ icon-row {td="note" lucide="sticky-note"} ]]]
[[[ icon-row {td="file_code" lucide="file-code"} ]]]

### Folders and organization

[[[ icon-row {td="folder" lucide="folder"} ]]]
[[[ icon-row {td="archive" lucide="archive"} ]]]
[[[ icon-row {td="container" lucide="box"} ]]]
[[[ icon-row {td="package" lucide="package"} ]]]
[[[ icon-row {td="briefcase" lucide="briefcase"} ]]]
[[[ icon-row {td="inbox" lucide="inbox"} ]]]
[[[ icon-row {td="layers" lucide="layers"} ]]]
[[[ icon-row {td="library" lucide="library"} ]]]

### Communication

[[[ icon-row {td="mail" lucide="mail"} ]]]
[[[ icon-row {td="message" lucide="message-circle"} ]]]
[[[ icon-row {td="megaphone" lucide="megaphone"} ]]]
[[[ icon-row {td="bell" lucide="bell"} ]]]
[[[ icon-row {td="phone" lucide="phone"} ]]]
[[[ icon-row {td="radio" lucide="radio"} ]]]
[[[ icon-row {td="send" lucide="send"} ]]]

### People

[[[ icon-row {td="user" lucide="user"} ]]]
[[[ icon-row {td="users" lucide="users"} ]]]
[[[ icon-row {td="contact" lucide="contact"} ]]]
[[[ icon-row {td="hand" lucide="hand"} ]]]

### Nature

[[[ icon-row {td="leaf" lucide="leaf"} ]]]
[[[ icon-row {td="flower" lucide="flower-2"} ]]]
[[[ icon-row {td="tree" lucide="tree-pine"} ]]]
[[[ icon-row {td="sun" lucide="sun"} ]]]
[[[ icon-row {td="moon" lucide="moon"} ]]]
[[[ icon-row {td="cloud" lucide="cloud"} ]]]
[[[ icon-row {td="mountain" lucide="mountain"} ]]]
[[[ icon-row {td="waves" lucide="waves"} ]]]
[[[ icon-row {td="snowflake" lucide="snowflake"} ]]]
[[[ icon-row {td="flame" lucide="flame"} ]]]
[[[ icon-row {td="droplet" lucide="droplet"} ]]]

### Science and tech

[[[ icon-row {td="flask" lucide="flask-conical"} ]]]
[[[ icon-row {td="atom" lucide="atom"} ]]]
[[[ icon-row {td="cpu" lucide="cpu"} ]]]
[[[ icon-row {td="code" lucide="code"} ]]]
[[[ icon-row {td="terminal" lucide="terminal"} ]]]
[[[ icon-row {td="database" lucide="database"} ]]]
[[[ icon-row {td="server" lucide="server"} ]]]
[[[ icon-row {td="bug" lucide="bug"} ]]]
[[[ icon-row {td="circuit" lucide="circuit-board"} ]]]
[[[ icon-row {td="binary" lucide="binary"} ]]]

### Creative

[[[ icon-row {td="palette" lucide="palette"} ]]]
[[[ icon-row {td="pen" lucide="pen"} ]]]
[[[ icon-row {td="brush" lucide="paintbrush"} ]]]
[[[ icon-row {td="camera" lucide="camera"} ]]]
[[[ icon-row {td="music" lucide="music"} ]]]
[[[ icon-row {td="film" lucide="film"} ]]]
[[[ icon-row {td="image" lucide="image"} ]]]
[[[ icon-row {td="mic" lucide="mic"} ]]]
[[[ icon-row {td="headphones" lucide="headphones"} ]]]

### Status and emotion

[[[ icon-row {td="heart" lucide="heart"} ]]]
[[[ icon-row {td="star" lucide="star"} ]]]
[[[ icon-row {td="flag" lucide="flag"} ]]]
[[[ icon-row {td="trophy" lucide="trophy"} ]]]
[[[ icon-row {td="target" lucide="target"} ]]]
[[[ icon-row {td="bookmark" lucide="bookmark"} ]]]
[[[ icon-row {td="thumbs_up" lucide="thumbs-up"} ]]]
[[[ icon-row {td="check" lucide="circle-check"} ]]]
[[[ icon-row {td="alert" lucide="triangle-alert"} ]]]
[[[ icon-row {td="info" lucide="info"} ]]]
[[[ icon-row {td="sparkles" lucide="sparkles"} ]]]
[[[ icon-row {td="crown" lucide="crown"} ]]]

### Shapes

[[[ icon-row {td="circle" lucide="circle"} ]]]
[[[ icon-row {td="square" lucide="square"} ]]]
[[[ icon-row {td="diamond" lucide="diamond"} ]]]
[[[ icon-row {td="hexagon" lucide="hexagon"} ]]]
[[[ icon-row {td="triangle" lucide="triangle"} ]]]
[[[ icon-row {td="zap" lucide="zap"} ]]]
[[[ icon-row {td="hash" lucide="hash"} ]]]
[[[ icon-row {td="at_sign" lucide="at-sign"} ]]]
[[[ icon-row {td="infinity" lucide="infinity"} ]]]

### Navigation and travel

[[[ icon-row {td="compass" lucide="compass"} ]]]
[[[ icon-row {td="map" lucide="map"} ]]]
[[[ icon-row {td="globe" lucide="globe"} ]]]
[[[ icon-row {td="home" lucide="house"} ]]]
[[[ icon-row {td="rocket" lucide="rocket"} ]]]
[[[ icon-row {td="plane" lucide="plane"} ]]]
[[[ icon-row {td="car" lucide="car"} ]]]
[[[ icon-row {td="ship" lucide="ship"} ]]]
[[[ icon-row {td="signpost" lucide="signpost"} ]]]

### Time

[[[ icon-row {td="clock" lucide="clock"} ]]]
[[[ icon-row {td="calendar" lucide="calendar"} ]]]
[[[ icon-row {td="timer" lucide="timer"} ]]]
[[[ icon-row {td="hourglass" lucide="hourglass"} ]]]

### Tools

[[[ icon-row {td="wrench" lucide="wrench"} ]]]
[[[ icon-row {td="hammer" lucide="hammer"} ]]]
[[[ icon-row {td="key" lucide="key"} ]]]
[[[ icon-row {td="keyboard" lucide="keyboard"} ]]]
[[[ icon-row {td="lock" lucide="lock"} ]]]
[[[ icon-row {td="shield" lucide="shield"} ]]]
[[[ icon-row {td="link" lucide="link"} ]]]
[[[ icon-row {td="magnet" lucide="magnet"} ]]]
[[[ icon-row {td="scissors" lucide="scissors"} ]]]
[[[ icon-row {td="lightbulb" lucide="lightbulb"} ]]]
[[[ icon-row {td="glasses" lucide="glasses"} ]]]

### Data and charts

[[[ icon-row {td="chart" lucide="chart-bar"} ]]]
[[[ icon-row {td="pie_chart" lucide="chart-pie"} ]]]
[[[ icon-row {td="trending" lucide="trending-up"} ]]]
[[[ icon-row {td="table" lucide="table"} ]]]
[[[ icon-row {td="kanban" lucide="kanban"} ]]]

### Education

[[[ icon-row {td="graduation" lucide="graduation-cap"} ]]]
[[[ icon-row {td="school" lucide="school"} ]]]
[[[ icon-row {td="pencil" lucide="pencil"} ]]]

### Food and drink

[[[ icon-row {td="coffee" lucide="coffee"} ]]]
[[[ icon-row {td="pizza" lucide="pizza"} ]]]
[[[ icon-row {td="apple" lucide="apple"} ]]]

### Misc

[[[ icon-row {td="gift" lucide="gift"} ]]]
[[[ icon-row {td="puzzle" lucide="puzzle"} ]]]
[[[ icon-row {td="gamepad" lucide="gamepad-2"} ]]]
[[[ icon-row {td="ticket" lucide="ticket"} ]]]
[[[ icon-row {td="tag" lucide="tag"} ]]]
[[[ icon-row {td="pin" lucide="pin"} ]]]
[[[ icon-row {td="trash" lucide="trash-2"} ]]]
[[[ icon-row {td="wand" lucide="wand-sparkles"} ]]]
[[[ icon-row {td="eye" lucide="eye"} ]]]
[[[ icon-row {td="search" lucide="search"} ]]]
[[[ icon-row {td="settings" lucide="settings"} ]]]

### Arrows and direction

[[[ icon-row {td="arrow_left" lucide="arrow-left"} ]]]
[[[ icon-row {td="arrow_right" lucide="arrow-right"} ]]]
[[[ icon-row {td="arrow_up" lucide="arrow-up"} ]]]
[[[ icon-row {td="arrow_down" lucide="arrow-down"} ]]]
[[[ icon-row {td="arrow_left_right" lucide="arrow-left-right"} ]]]
[[[ icon-row {td="arrow_up_down" lucide="arrow-up-down"} ]]]
[[[ icon-row {td="chevron_left" lucide="chevron-left"} ]]]
[[[ icon-row {td="chevron_right" lucide="chevron-right"} ]]]
[[[ icon-row {td="chevron_up" lucide="chevron-up"} ]]]
[[[ icon-row {td="chevron_down" lucide="chevron-down"} ]]]
[[[ icon-row {td="external_link" lucide="external-link"} ]]]
[[[ icon-row {td="move" lucide="move"} ]]]
[[[ icon-row {td="refresh" lucide="refresh-cw"} ]]]
[[[ icon-row {td="rotate" lucide="rotate-cw"} ]]]

### Actions

[[[ icon-row {td="plus" lucide="plus"} ]]]
[[[ icon-row {td="minus" lucide="minus"} ]]]
[[[ icon-row {td="x" lucide="x"} ]]]
[[[ icon-row {td="edit" lucide="pencil-line"} ]]]
[[[ icon-row {td="save" lucide="save"} ]]]
[[[ icon-row {td="download" lucide="download"} ]]]
[[[ icon-row {td="upload" lucide="upload"} ]]]
[[[ icon-row {td="share" lucide="share-2"} ]]]
[[[ icon-row {td="copy" lucide="copy"} ]]]
[[[ icon-row {td="print" lucide="printer"} ]]]
[[[ icon-row {td="filter" lucide="filter"} ]]]
[[[ icon-row {td="sort" lucide="arrow-up-down"} ]]]
[[[ icon-row {td="undo" lucide="undo-2"} ]]]
[[[ icon-row {td="redo" lucide="redo-2"} ]]]
[[[ icon-row {td="log_in" lucide="log-in"} ]]]
[[[ icon-row {td="log_out" lucide="log-out"} ]]]

### Media

[[[ icon-row {td="play" lucide="play"} ]]]
[[[ icon-row {td="pause" lucide="pause"} ]]]
[[[ icon-row {td="stop" lucide="square"} ]]]
[[[ icon-row {td="volume" lucide="volume-2"} ]]]

### Layout

[[[ icon-row {td="list" lucide="list"} ]]]
[[[ icon-row {td="grid" lucide="layout-grid"} ]]]
[[[ icon-row {td="sidebar" lucide="panel-left"} ]]]
[[[ icon-row {td="menu" lucide="menu"} ]]]
[[[ icon-row {td="more" lucide="more-horizontal"} ]]]
[[[ icon-row {td="maximize" lucide="maximize-2"} ]]]
[[[ icon-row {td="minimize" lucide="minimize-2"} ]]]

### Status (semantic)

[[[ icon-row {td="success" lucide="circle-check"} ]]]
[[[ icon-row {td="warning" lucide="triangle-alert"} ]]]
[[[ icon-row {td="error" lucide="x-circle"} ]]]
[[[ icon-row {td="help" lucide="circle-help"} ]]]
[[[ icon-row {td="loading" lucide="loader"} ]]]

### Combat and gaming

[[[ icon-row {td="sword" lucide="sword"} ]]]
[[[ icon-row {td="swords" lucide="swords"} ]]]
[[[ icon-row {td="crosshair" lucide="crosshair"} ]]]
[[[ icon-row {td="skull" lucide="skull"} ]]]

### Connectivity

[[[ icon-row {td="wifi" lucide="wifi"} ]]]
[[[ icon-row {td="bluetooth" lucide="bluetooth"} ]]]
[[[ icon-row {td="power" lucide="power"} ]]]
[[[ icon-row {td="smile" lucide="smile"} ]]]
[[[ icon-row {td="laugh" lucide="laugh"} ]]]
[[[ icon-row {td="thinking" lucide="brain"} ]]]
[[[ icon-row {td="thumbs_down" lucide="thumbs-down"} ]]]
[[[ icon-row {td="wave" lucide="hand"} ]]]
[[[ icon-row {td="clap" lucide="hand-metal"} ]]]
[[[ icon-row {td="fire" lucide="flame"} ]]]
[[[ icon-row {td="hundred" lucide="percent"} ]]]
[[[ icon-row {td="warning_sign" lucide="triangle-alert"} ]]]
[[[ icon-row {td="construction" lucide="construction"} ]]]
[[[ icon-row {td="tada" lucide="party-popper"} ]]]
[[[ icon-row {td="party" lucide="party-popper"} ]]]
[[[ icon-row {td="eyes" lucide="scan-eye"} ]]]
[[[ icon-row {td="brain" lucide="brain"} ]]]
[[[ icon-row {td="memo" lucide="notebook-pen"} ]]]
[[[ icon-row {td="bulb" lucide="lightbulb"} ]]]
[[[ icon-row {td="money" lucide="banknote"} ]]]
[[[ icon-row {td="gem" lucide="gem"} ]]]
[[[ icon-row {td="skull_crossbones" lucide="skull"} ]]]
[[[ icon-row {td="ghost" lucide="ghost"} ]]]
[[[ icon-row {td="robot" lucide="bot"} ]]]
[[[ icon-row {td="unicorn" lucide="horse"} ]]]
[[[ icon-row {td="rainbow" lucide="rainbow"} ]]]
[[[ icon-row {td="earth" lucide="earth"} ]]]
[[[ icon-row {td="tornado" lucide="tornado"} ]]]
[[[ icon-row {td="comet" lucide="sparkle"} ]]]
[[[ icon-row {td="pill" lucide="pill"} ]]]
[[[ icon-row {td="dna" lucide="dna"} ]]]
[[[ icon-row {td="microbe" lucide="bug"} ]]]
[[[ icon-row {td="seedling" lucide="sprout"} ]]]
[[[ icon-row {td="cactus" lucide="tree-palm"} ]]]
[[[ icon-row {td="mushroom" lucide="cloud-fog"} ]]]
[[[ icon-row {td="cherry" lucide="cherry"} ]]]
[[[ icon-row {td="hot_pepper" lucide="flame"} ]]]
[[[ icon-row {td="beer" lucide="beer"} ]]]
[[[ icon-row {td="wine" lucide="wine"} ]]]
[[[ icon-row {td="cake" lucide="cake"} ]]]
[[[ icon-row {td="ice_cream" lucide="ice-cream-cone"} ]]]
[[[ icon-row {td="popcorn" lucide="popcorn"} ]]]
[[[ icon-row {td="sushi" lucide="fish"} ]]]
[[[ icon-row {td="taco" lucide="sandwich"} ]]]
[[[ icon-row {td="egg" lucide="egg"} ]]]
[[[ icon-row {td="bread" lucide="croissant"} ]]]
[[[ icon-row {td="cheese" lucide="triangle"} ]]]
[[[ icon-row {td="meat" lucide="beef"} ]]]
[[[ icon-row {td="salad" lucide="salad"} ]]]
[[[ icon-row {td="cookie" lucide="cookie"} ]]]
[[[ icon-row {td="chocolate" lucide="candy"} ]]]
[[[ icon-row {td="candy" lucide="candy"} ]]]
[[[ icon-row {td="lollipop" lucide="lollipop"} ]]]

### Animals

[[[ icon-row {td="dog" lucide="dog"} ]]]
[[[ icon-row {td="cat" lucide="cat"} ]]]
[[[ icon-row {td="bird" lucide="bird"} ]]]
[[[ icon-row {td="fish" lucide="fish"} ]]]
[[[ icon-row {td="butterfly" lucide="bug"} ]]]
[[[ icon-row {td="turtle" lucide="turtle"} ]]]
[[[ icon-row {td="snake" lucide="squiggle"} ]]]
[[[ icon-row {td="fox" lucide="dog"} ]]]
[[[ icon-row {td="bear" lucide="paw-print"} ]]]
[[[ icon-row {td="penguin" lucide="bird"} ]]]
[[[ icon-row {td="whale" lucide="fish"} ]]]
[[[ icon-row {td="dolphin" lucide="fish"} ]]]
[[[ icon-row {td="octopus" lucide="fish"} ]]]
[[[ icon-row {td="bee" lucide="bug"} ]]]
[[[ icon-row {td="ant" lucide="bug"} ]]]
[[[ icon-row {td="spider" lucide="bug"} ]]]
[[[ icon-row {td="frog" lucide="frog"} ]]]
[[[ icon-row {td="monkey" lucide="paw-print"} ]]]
[[[ icon-row {td="pig" lucide="paw-print"} ]]]
[[[ icon-row {td="cow" lucide="paw-print"} ]]]
[[[ icon-row {td="horse" lucide="horse"} ]]]
[[[ icon-row {td="chicken" lucide="bird"} ]]]
[[[ icon-row {td="duck" lucide="bird"} ]]]
[[[ icon-row {td="eagle" lucide="bird"} ]]]
[[[ icon-row {td="owl" lucide="bird"} ]]]
[[[ icon-row {td="bat" lucide="bat"} ]]]
[[[ icon-row {td="scorpion" lucide="bug"} ]]]
[[[ icon-row {td="crab" lucide="fish"} ]]]
[[[ icon-row {td="shrimp" lucide="fish"} ]]]
[[[ icon-row {td="squid" lucide="fish"} ]]]

### Faces and emotions

[[[ icon-row {td="cry" lucide="frown"} ]]]
[[[ icon-row {td="angry" lucide="angry"} ]]]
[[[ icon-row {td="confused" lucide="circle-help"} ]]]
[[[ icon-row {td="cool" lucide="smile"} ]]]
[[[ icon-row {td="nerd" lucide="glasses"} ]]]
[[[ icon-row {td="sick" lucide="thermometer"} ]]]
[[[ icon-row {td="dizzy" lucide="rotate-cw"} ]]]
[[[ icon-row {td="sleeping" lucide="moon"} ]]]
[[[ icon-row {td="wink" lucide="smile"} ]]]
[[[ icon-row {td="kiss" lucide="heart"} ]]]
[[[ icon-row {td="tongue" lucide="smile"} ]]]
[[[ icon-row {td="scream" lucide="megaphone"} ]]]
[[[ icon-row {td="fear" lucide="triangle-alert"} ]]]
[[[ icon-row {td="hug" lucide="heart-handshake"} ]]]
[[[ icon-row {td="pray" lucide="hand"} ]]]
[[[ icon-row {td="fist" lucide="hand"} ]]]
[[[ icon-row {td="muscle" lucide="dumbbell"} ]]]
[[[ icon-row {td="raised_hand" lucide="hand"} ]]]
[[[ icon-row {td="ok_hand" lucide="circle-check"} ]]]
[[[ icon-row {td="peace" lucide="hand"} ]]]
[[[ icon-row {td="point_up" lucide="arrow-up"} ]]]
[[[ icon-row {td="point_down" lucide="arrow-down"} ]]]
[[[ icon-row {td="point_left" lucide="arrow-left"} ]]]
[[[ icon-row {td="point_right" lucide="arrow-right"} ]]]

### Objects

[[[ icon-row {td="ring" lucide="circle"} ]]]
[[[ icon-row {td="watch" lucide="watch"} ]]]
[[[ icon-row {td="hat" lucide="hard-hat"} ]]]
[[[ icon-row {td="shirt" lucide="shirt"} ]]]
[[[ icon-row {td="dress" lucide="shirt"} ]]]
[[[ icon-row {td="shoe" lucide="footprints"} ]]]
[[[ icon-row {td="bag" lucide="shopping-bag"} ]]]
[[[ icon-row {td="umbrella" lucide="umbrella"} ]]]
[[[ icon-row {td="tent" lucide="tent"} ]]]
[[[ icon-row {td="candle" lucide="candle-stick-chart"} ]]]
[[[ icon-row {td="lantern" lucide="lamp"} ]]]
[[[ icon-row {td="mirror" lucide="square"} ]]]
[[[ icon-row {td="soap" lucide="droplets"} ]]]
[[[ icon-row {td="tooth" lucide="square"} ]]]
[[[ icon-row {td="bone" lucide="bone"} ]]]

### Sports

[[[ icon-row {td="soccer" lucide="circle-dot"} ]]]
[[[ icon-row {td="basketball" lucide="circle-dot"} ]]]
[[[ icon-row {td="football" lucide="circle-dot"} ]]]
[[[ icon-row {td="tennis" lucide="circle-dot"} ]]]
[[[ icon-row {td="baseball" lucide="circle-dot"} ]]]
[[[ icon-row {td="volleyball" lucide="circle-dot"} ]]]
[[[ icon-row {td="golf" lucide="flag"} ]]]
[[[ icon-row {td="bowling" lucide="circle"} ]]]
[[[ icon-row {td="boxing" lucide="dumbbell"} ]]]
[[[ icon-row {td="ski" lucide="mountain-snow"} ]]]
[[[ icon-row {td="snowboard" lucide="mountain-snow"} ]]]
[[[ icon-row {td="surfing" lucide="waves"} ]]]
[[[ icon-row {td="swimming" lucide="waves"} ]]]
[[[ icon-row {td="cycling" lucide="bike"} ]]]
[[[ icon-row {td="wrestling" lucide="users"} ]]]
[[[ icon-row {td="medal" lucide="medal"} ]]]

### Weather

[[[ icon-row {td="rain" lucide="cloud-rain"} ]]]
[[[ icon-row {td="snow" lucide="cloud-snow"} ]]]
[[[ icon-row {td="fog" lucide="cloud-fog"} ]]]
[[[ icon-row {td="wind" lucide="wind"} ]]]
[[[ icon-row {td="thunder" lucide="cloud-lightning"} ]]]
[[[ icon-row {td="hurricane" lucide="tornado"} ]]]
[[[ icon-row {td="temperature" lucide="thermometer"} ]]]
[[[ icon-row {td="thermometer" lucide="thermometer"} ]]]

### Symbols

[[[ icon-row {td="recycle" lucide="recycle"} ]]]
[[[ icon-row {td="peace_sign" lucide="peace"} ]]]
[[[ icon-row {td="yin_yang" lucide="circle-half"} ]]]
[[[ icon-row {td="cross" lucide="cross"} ]]]
[[[ icon-row {td="crescent" lucide="moon"} ]]]
[[[ icon-row {td="om" lucide="infinity"} ]]]
[[[ icon-row {td="wheelchair" lucide="accessibility"} ]]]
[[[ icon-row {td="biohazard" lucide="biohazard"} ]]]
[[[ icon-row {td="radioactive" lucide="radiation"} ]]]
[[[ icon-row {td="trident" lucide="triangle"} ]]]
[[[ icon-row {td="anchor" lucide="anchor"} ]]]
[[[ icon-row {td="fleur_de_lis" lucide="flower-2"} ]]]

### Music and instruments

[[[ icon-row {td="guitar" lucide="guitar"} ]]]
[[[ icon-row {td="drum" lucide="drum"} ]]]
[[[ icon-row {td="trumpet" lucide="music"} ]]]
[[[ icon-row {td="violin" lucide="music"} ]]]
[[[ icon-row {td="piano" lucide="piano"} ]]]
[[[ icon-row {td="saxophone" lucide="music"} ]]]

### Vehicles

[[[ icon-row {td="bus" lucide="bus"} ]]]
[[[ icon-row {td="train" lucide="train"} ]]]
[[[ icon-row {td="bicycle" lucide="bike"} ]]]
[[[ icon-row {td="motorcycle" lucide="bike"} ]]]
[[[ icon-row {td="helicopter" lucide="plane"} ]]]
[[[ icon-row {td="sailboat" lucide="sailboat"} ]]]
[[[ icon-row {td="canoe" lucide="sailboat"} ]]]
[[[ icon-row {td="ambulance" lucide="ambulance"} ]]]
[[[ icon-row {td="fire_truck" lucide="truck"} ]]]
[[[ icon-row {td="police_car" lucide="car"} ]]]
[[[ icon-row {td="taxi" lucide="car"} ]]]

### Buildings

[[[ icon-row {td="hospital" lucide="hospital"} ]]]
[[[ icon-row {td="church" lucide="church"} ]]]
[[[ icon-row {td="mosque" lucide="building"} ]]]
[[[ icon-row {td="temple" lucide="building"} ]]]
[[[ icon-row {td="castle" lucide="castle"} ]]]
[[[ icon-row {td="stadium" lucide="building"} ]]]
[[[ icon-row {td="factory" lucide="factory"} ]]]
[[[ icon-row {td="office" lucide="building-2"} ]]]
[[[ icon-row {td="bank" lucide="landmark"} ]]]

### Unicode symbols and typography

[[[ icon-row {td="emdash" lucide="minus"} ]]]
[[[ icon-row {td="endash" lucide="minus"} ]]]
[[[ icon-row {td="ellipsis" lucide="more-horizontal"} ]]]
[[[ icon-row {td="bullet" lucide="circle"} ]]]
[[[ icon-row {td="middot" lucide="circle"} ]]]
[[[ icon-row {td="copyright" lucide="circle"} ]]]
[[[ icon-row {td="registered" lucide="circle"} ]]]
[[[ icon-row {td="trademark" lucide="badge"} ]]]
[[[ icon-row {td="degree" lucide="thermometer"} ]]]
[[[ icon-row {td="section" lucide="hash"} ]]]
[[[ icon-row {td="pilcrow" lucide="pilcrow"} ]]]
[[[ icon-row {td="dagger" lucide="cross"} ]]]
[[[ icon-row {td="double_dagger" lucide="cross"} ]]]
[[[ icon-row {td="checkmark" lucide="check"} ]]]
[[[ icon-row {td="ballot_x" lucide="x"} ]]]
[[[ icon-row {td="left_arrow" lucide="arrow-left"} ]]]
[[[ icon-row {td="right_arrow" lucide="arrow-right"} ]]]
[[[ icon-row {td="up_arrow" lucide="arrow-up"} ]]]
[[[ icon-row {td="down_arrow" lucide="arrow-down"} ]]]
[[[ icon-row {td="double_right_arrow" lucide="arrow-right"} ]]]
[[[ icon-row {td="left_right_arrow" lucide="arrow-left-right"} ]]]
[[[ icon-row {td="approx" lucide="equal"} ]]]
[[[ icon-row {td="not_equal" lucide="equal-not"} ]]]
[[[ icon-row {td="less_equal" lucide="chevron-left"} ]]]
[[[ icon-row {td="greater_equal" lucide="chevron-right"} ]]]
[[[ icon-row {td="empty_set" lucide="circle"} ]]]
[[[ icon-row {td="element_of" lucide="log-in"} ]]]
[[[ icon-row {td="subset" lucide="chevron-left"} ]]]
[[[ icon-row {td="superset" lucide="chevron-right"} ]]]
[[[ icon-row {td="union" lucide="merge"} ]]]
[[[ icon-row {td="intersection" lucide="merge"} ]]]
[[[ icon-row {td="forall" lucide="a-large-small"} ]]]
[[[ icon-row {td="exists" lucide="search"} ]]]
[[[ icon-row {td="therefore" lucide="triangle"} ]]]
[[[ icon-row {td="because" lucide="triangle"} ]]]

### Technology and gadgets

[[[ icon-row {td="laptop" lucide="laptop"} ]]]
[[[ icon-row {td="desktop" lucide="monitor"} ]]]
[[[ icon-row {td="tablet" lucide="tablet"} ]]]
[[[ icon-row {td="smartphone" lucide="smartphone"} ]]]
[[[ icon-row {td="printer" lucide="printer"} ]]]
[[[ icon-row {td="mouse" lucide="mouse"} ]]]
[[[ icon-row {td="joystick" lucide="joystick"} ]]]
[[[ icon-row {td="battery" lucide="battery"} ]]]
[[[ icon-row {td="plug" lucide="plug"} ]]]
[[[ icon-row {td="satellite" lucide="satellite"} ]]]
[[[ icon-row {td="telescope" lucide="telescope"} ]]]
[[[ icon-row {td="microscope" lucide="microscope"} ]]]

### Activities

[[[ icon-row {td="running" lucide="person-standing"} ]]]
[[[ icon-row {td="dancing" lucide="music"} ]]]
[[[ icon-row {td="camping" lucide="tent"} ]]]
[[[ icon-row {td="fishing_pole" lucide="fish"} ]]]
[[[ icon-row {td="climbing" lucide="mountain"} ]]]
[[[ icon-row {td="yoga" lucide="person-standing"} ]]]
[[[ icon-row {td="meditation" lucide="person-standing"} ]]]

### Nature (additional)

[[[ icon-row {td="volcano" lucide="mountain"} ]]]
[[[ icon-row {td="desert" lucide="sun"} ]]]
[[[ icon-row {td="island" lucide="palmtree"} ]]]
[[[ icon-row {td="coral" lucide="fish"} ]]]
[[[ icon-row {td="feather" lucide="feather"} ]]]
[[[ icon-row {td="paw" lucide="paw-print"} ]]]
