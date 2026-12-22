# How the scenes are drawn

Every scene in this crate is drawn the same way: no images, no sprites and no assets, only a function that says what colour each pixel is.
This note goes through how that function is built and what keeps the result calm and legible at a few dozen pixels.
The tools it names, `Pixels`, `Braille` and the modules `color`, `noise` and `shape`, are this crate's own, for drawing scenes of your own; the file names are under [`src/scenes/`](../src/scenes/).

## Pixels from half blocks

A terminal cell is about twice as tall as it is wide, so it holds two square pixels, one above the other.
The cell is drawn as `▀` (upper half block): the foreground colour paints the upper pixel and the background colour paints the lower one.
When both pixels have the same colour, the cell is a space with that background instead, which keeps the output small.
`Pixels` draws a picture this way; `Pixels::from_fn` asks a function for the colour of each pixel.

```rust
let picture = Pixels::from_fn(area.width, 2 * area.height, |x, row| pixel(x, row));
picture.render(area, buf);
```

An area of `width × height` cells is therefore a picture of `width × 2·height` pixels.
The colours are 24-bit, so the terminal has to show true colour.

## A scene is a function of a pixel

Each scene has a `pixel(x, row)` method that returns the colour at one pixel.
It asks the things in the view, nearest first, whether they stand at that pixel, and the first that does gives the colour.
In `edinburgh.rs` the order is the nearest rows of roofs, the monument, the next row, the clock tower, the hotel, another row, the bank, another row, the castle, the spire, the distant town, the hills and finally the sky.

```rust
for street in &self.near {
    if let Some(color) = built(street) {
        return color;
    }
}
if let Some(part) = monument(dx, py, dot) {
    return part.paint();
}
// ... and so on back to the sky
```

Asking nearest first is the painter's algorithm turned round.
Nothing is drawn twice, and hiding one thing behind another needs no extra work: a nearer roof simply answers first.

The shapes are small functions that take a point and return `Option<Part>`.
A `Part` names a material and how much light falls on it, such as `Part::Stone(0.8)` or `Part::Window(true)`.
Its `paint()` method turns it into a colour for the panorama, and its `faint()` method turns it into a colour for the sketch.
Keeping the shape apart from the colour lets the same shape serve both, and lets the light be tuned without touching the geometry.

## Laying out the view

The scenes use three ways of placing things.

**A picture in its own units.**
`edinburgh.rs`, `dubrovnik.rs` and `mount_fuji.rs` describe the view as a flat picture whose units are its own height.
Outlines are lists of points: `shape::profile(points, x)` gives the height of a skyline or a crag at `x`, and `inside(points, p)` tests a polygon.
A landmark that has to keep its place on any width gets coordinates of its own.
The pagoda in `mount_fuji.rs` is measured from the tip of its spire so that it stays near the right edge of a wide screen, and the castle in `edinburgh.rs` has its own `Place`, 1.45 times the scale of the rest, so that it holds the middle of the view.

**Perspective from an eye.**
`midnight_tokyo.rs` and `yozakura.rs` lay the scene out in metres and look at it from an eye a fixed height up: 250 m over Tokyo, 6 m over the moat.
Each pixel is a ray from the eye.
In Tokyo the buildings stand in rows across the view, and the ray is tested against the rows from the nearest back until it meets a front, a side or a roof.
Along the moat the wall and the trees behind it are upright planes along each bank, and the festival stalls are boxes.
The cherry crowns, the paper lanterns and the people are balls, but they are drawn as discs on the screen, sorted by depth.
At this resolution a disc reads the same as a sphere and costs far less.
Where a ray comes down on the water it is mirrored and followed on, so the water shows the blossom and the lights.

**A vanishing point.**
In `venice.rs` the fronts of the palaces lie on lines that run out from the point where the two banks meet.
So the depth and the height of a pixel on a front follow from its position directly, without casting a ray.

`mont_saint_michel.rs` is the oldest scene and the odd one out: the Mount is a set of polygons filled with Braille dots, and its reflection is the same dots turned over.

All the scenes scale from the screen's height.
The `horizon` a `Panorama` is given sets how far down the view's foreground begins, `horizon × 17 / 11` rows down, and the picture is scaled so that its landmarks stand above that row.
A list or a dialog can then cover the foreground without hiding anything worth seeing.

## Legible at a few dozen pixels

A landmark that is 40 pixels tall is mostly its outline against the sky, so the outline is drawn first and drawn with care.
The castle in `edinburgh.rs` steps along the top of its crag, a range here and a hall there, each standing on the rock where it is, and its walls follow the rock up and down.
The Gothic monument has a gap of sky between its pinnacles and its body, and a pointed arch through its foot; without them it is only a dark spike.

Thin things are kept from vanishing and from wobbling.
A half width is never less than half a pixel (`half.max(0.5 * dot)`), so a spire stays at least one pixel wide on a small screen.
A thin upright stands on the middle of a pixel (`Place::column` rounds to `floor() + 0.5`), so it is drawn one pixel wide instead of two half-lit ones.

Detail is drawn only where there is room for it.
The saltire on Edinburgh's flag shows its white cross only when the flag is at least 4 pixels wide, and the clock shows its hands only when its face has a radius of 3 pixels or more.
At smaller sizes they are a plain blue flag and a glowing face.
A clock face of five pixels with hands drawn on it does not read as a clock at all; it reads as an eye.

Shapes are also checked for what else they might look like.
A slender turret on a long plain block reads as a factory chimney, so it was taken out; a needle on a fat block reads as a television tower, so the spire became a square tower with a needle growing out of it.

## Colour and light

Each material has a dark colour and a lit colour, and a part carries a light level from 0 to 1 that mixes between them with `color::mix(dark, lit, light)`.
The light comes from somewhere and falls on things in a way that can be reasoned about:

- The castle is floodlit from below, so its stone is brightest at the foot (`smoothstep(top, foot, py)`), the west corner of each building is in shade, and a few columns of the crag catch the light under the walls.
- Windows are lit by chance, a few in each row, warm against the blue.
- The foot of each row of houses warms toward the colour of the street lamps, so the streets between the rows glow where they show.

Distance is shown by mixing toward a haze colour, more for each row further off.
The sky is a few colour stops, from the zenith down to a warm glow at the horizon, with the last stretch eased so the glow hugs the hills.

Warm light against cool shade does most of the work.
At dusk in Edinburgh the slate, the stone in shadow and the sky are blue, and only the floodlights, the windows and the streets are warm.

## Variety without randomness

Nothing in a scene is random.
`noise::hash(x, y, salt)` turns integers into a number from 0 to 1 that is always the same for the same arguments, and `noise::noise(x, salt)` wanders smoothly between such numbers; `noise::noise2` does the same over the plane.
Which windows are lit, how wide a house is, whether its roof is hipped and how its slates are toned all come from hashes of its position.
The same scene is drawn on every run, on every machine, and a test can compare two frames cell by cell.

Rows of buildings are laid out by a plan rather than one by one.
A `Plan` in `edinburgh.rs` gives a row's span, eave line, storey height, how many houses have stepped gables, how many are floodlit and how many windows are lit, and where the row has gaps so that the bank and the crag show through.
The street function walks along the row, rolling each house's width, storeys and roof from the hash.

## Motion

Everything that moves is a function of one clock in seconds.
No positions or speeds are stored from one frame to the next: a cloud is at `across + clock × 0.0008`, a flag waves as `sin(clock × 0.9 − fx × 4) × fx`, and a petal falls along a path that the clock picks out.
The petals are drawn last, over the finished picture, with `Pixels::blend`.
The viewer runs the clock on with real time, but never by more than 0.1 s a frame, so a terminal that was hidden for a minute does not send the clouds leaping when it comes back.
Holding the clock holds the scene, which is how `--still` works.

The motion is slow and nothing blinks.
The clouds drift too slowly to see them move, the light on water slides, the red lights on Tokyo's roofs swell and fade together, and petals fall one by one.
Nothing switches on and off, and a cell never jumps from one colour to an unrelated one; `mont_saint_michel.rs` has a test that the ripples rise from nothing and never jump.
Calm motion is what lets a scene stay behind an app without pulling the eye away from it.

Even the clock on Edinburgh's tower is set by the one clock: when it is big enough to show hands, it reads the clock as the time of day, in seconds since midnight.
The viewer starts its clock at the local time, so the tower shows the hour it is.

## Keeping it cheap

Most of a view holds still, so it is worked out once.
For each size of the area, every pixel is laid out as one of three kinds of paint:

```rust
enum Paint {
    Still(Color), // worked out once
    Sky,          // the clouds drift: worked out each frame
    Live,         // the flag, the clock: worked out each frame
}
```

The layout is kept in a `thread_local!` together with the width, height and horizon it was made for, and is laid again only when one of them changes.
Each frame then only works out the sky and the few small boxes marked live.
At 240 × 66 cells the first frame of Edinburgh takes about 7 ms and each frame after it about 1.3 ms in a release build.
Ratatui compares each frame with the last and sends only the cells that changed, so the terminal sees little traffic either.

## Sketches

A sketch draws a few of the same landmarks in faint Braille lines, to stand behind text.
A Braille cell holds 2 × 4 dots, so a sketch has twice the resolution of a panorama both across and down.
It samples the same shape functions at each dot, and `Braille::outline` lights a dot when it is inside a shape and one of its four neighbours is not.
Parts marked as filled, such as a clock face or a flag, are lit wherever they are.

The sketches are drawn in one shared palette of stone colours.
Each place has that palette in its own colours, in `stone.rs`, and `color::recolor` moves each colour to the nearest one of the place's, keeping most of how far it lay from it.

## Adding a scene

A scene for your own app needs none of this: a function that returns `Pixels`, as in [`themes/moonlit-bay.rs`](../themes/moonlit-bay.rs), is enough.
Put in `themes/` as a theme, such a function joins the gallery and can be used in notrium; [Making a theme](making-themes.md) shows how.
To add a scene to the ones here, make a module in `src/scenes/` with two functions:

```rust
pub(crate) fn panorama(buf: &mut Buffer, area: Rect, horizon: u16, clock: f64);
pub(crate) fn sketch(buf: &mut Buffer, area: Rect, clock: f64);
```

It also needs a variant of `Scene` in `src/lib.rs` with its name and title, listed in `Scene::ALL` and in the two `match`es that call each scene, and a palette in `src/scenes/stone.rs` for its sketch.
A few places name or count the scenes by hand: the crate docs in `src/lib.rs` ("seven scenes"), the tags the gallery finds each scene by in `src/bin/yozakura-gallery/catalog.rs`, and in both READMEs the table of scenes and the line that counts them.
Add the new scene to them as well, with a picture of it in `docs/images/` for the table.
The tests in `src/lib.rs` draw every scene at several sizes and check that each fills its area, holds still when its clock does, and changes only a little from one frame to the next.
Those in `src/bin/yozakura-gallery/` check that every scene has a name of its own and that the help names every scene and theme.

While drawing, it helps to render the buffer to an image at a few sizes, from 60 × 20 up to 240 × 66, and look at them side by side.
Start from the silhouette, check it at the smallest size, and add detail only where there is room for it.
