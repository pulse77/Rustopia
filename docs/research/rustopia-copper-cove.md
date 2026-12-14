# Rustopia • Copper Cove

## First pass — choose the light

Attach background-1920x1080.png for composition and rustopia_logo_gemini1.jpeg for style. Use the crab wordmark as the color reference. The flat Rust gear is useful for shape language only. Paste this prompt.

> Paint a background-only concept for Rustopia, a playful 2D building game. Imagine a little copper mining island a hundred years after the last shift. Salt air has turned the rooftops sea green. Grass has grown over the old machinery. The morning sun has just caught the exposed edges of the copper. The crab from the logo would feel right at home here.
>
> Match the supplied landscape's camera, three overlapping rolling ridgelines, open sky and upper-right sun. Borrow the wordmark's plump bevels, warm reflected light and confident, rounded shapes. Give the scenery softer edges and much less contrast than the wordmark. Use broad, clean color shapes with one shadow plane and a small painted highlight. It should read clearly at phone size.
>
> Begin with a misty turquoise sky #91D6D0. Float a few cream puffs of steam through it. In the upper right, paint a pale apricot sun like a polished brass button, small and soft enough to sit behind orange lettering. Fade the distant hills into blue-green sea glass #80B9B8. Bring the middle ridge forward in weathered verdigris #478F88. On a shoulder near the left, let a broken arc of three rounded gear teeth peek out of the grass, as if a giant old drive wheel has slowly become part of the island. In the foreground, use petrol teal #23575C with mossy lips and occasional tiny exposed copper seams #C87847. Keep copper to less than five percent of the landscape. Save the richest orange and the darkest outlines for the future logo.
>
> Keep the upper middle quiet for the wordmark and the lower middle calm for white menu text. Keep the charm in the silhouettes. No literal crab, logos, lettering, characters, buttons, buildings, factories, pipes across the frame, busy clockwork, black outlines, soot, gritty noise, lens flares or photorealism. Deliver one edge-to-edge 16:9 landscape with no interface.

## Second pass — generate independent pieces

For separate chats with just one uploaded sprite, use the [five self-contained prompts](copper-cove-independent-prompts.md). The workflow below assumes an approved concept image.

Attach the approved concept for lighting and the single matching PNG for shape. Start a fresh generation for each piece. Paste the common prompt plus one asset prompt below.

> Produce ONE production sprite for a side-scrolling 2D game. Use the concept only for color and material. Match the supplied sprite's canvas proportion, silhouette, margins and occupied area. Preserve its orientation and framing. Use clean antialiased edges, real alpha transparency outside the shape, no matte, no checkerboard, no text, no cast shadow on the canvas and no other layers. Light from above. Make the forms readable when reduced to the reference size.

For every hill add this paragraph.

> Make a horizontally seamless repeating strip. Continue the exact ridge height, slope, color and texture from right edge into left. Fill solid land all the way to the bottom edge. Leave everything above the ridge transparent. Follow the existing large peaks and dips. No isolated objects floating above the ridge. No sun, sky, fog overlay, clouds, distant scenery, frame or side padding. Keep the central area calm and use broad forms everywhere because the strip moves.

### hills3.png • distant sea glass • 512 × 256

> Paint the farthest ridge as soft, wind-smoothed turquoise headlands. Use #80B9B8 with planes of pale #A3CCBF catching morning haze. Let a few broad diagonal facets suggest mineral strata. Keep the highest peak plain since it passes behind the lettering. Almost no edge contrast. No machinery or small details.

### hills2.png • the buried wheel • 512 × 256

> Paint the middle ridge as verdigris-green hills #478F88 shaded with #397D79. Echo the rounded facets of the crab shell. On the left shoulder embed one short, moss-covered arc of an antique copper drive wheel. Three softened teeth, mostly buried, should be visible on a second look. Keep the arc inside the existing silhouette, its color close to the surrounding green. No complete cog, holes through the hill or bright metallic glints.

### hills1.png • copper outcrop • 512 × 128

> Paint a low, close strip of rounded petrol-teal rock #23575C with deep #1E474E undersides and a thin uneven lip of sea-green moss #418079. Reveal a couple of short, tapered copper seams beneath the moss near the outer shoulders. Give each seam one soft honey-colored edge. Leave the central valley simple and dark. Avoid a continuous bright line across the image.

### sun.png • brass button • 161 × 159

> Draw one almost circular pale honey sun #FFDA91, front facing, filling the reference bounds. Give it a slim apricot bevel, a cream inset rim and one broad soft reflection near the upper right. Suggest a brass button through the bevel alone. No teeth, rays, face, screw holes, outer glow or hard outline. Keep the disc opaque and the corners transparent.

### cloud.png • sea steam • 197 × 111

> Draw a single low, wide puff of warm ivory steam #FFF4DB. Use three joined rounded lobes, one slightly taller, and a flattened base with one shallow mint shadow #C4E4D9. Shape it like a soft puff escaping a kettle. Use mostly opaque fill. It must look natural flipped horizontally and repeated at tiny sizes. No spiral, trails, detached wisps, symbols, directional glint or heavy outline.

### sky.png • color swatch • 1920 × 1080

No generation needed. Start with a solid #91D6D0. The current title uses a solid #60D7F2 fill. The exported sky is a reference swatch. A gradient would require a renderer change.

## Assembly and review

- Keep the original exports as templates. Save generations separately. If working at 4×, reduce to the exact sizes above after checking alpha. Generators can approximate dimensions and seams. Check each strip repeated three times and repair any join before use.
- Back to front, draw sky, sun, clouds, hills3, clouds, hills2, clouds, hills1, clouds. The renderer already varies opacity, scale and mirroring across 20 clouds. One cloud file is enough.
- At 3 seconds compare against both clean captures. Check again with the logo and buttons visible. At 16:9 the tallest peak clips the upper edge. At 4:3 more sky shows. Keep distinctive details clear of the peak. Watch the moving layers for seams and passing tangencies with the crab claws.
- Try the sky and far ridge first, then the two closer strips. Judge the orange wordmark against them before polishing the sun and cloud. If the wheel draws your eye before the crab, mute its copper to green.
- These PNGs are design references. The current client reads RTTEX and shares background textures with gameplay. For a menu-only reskin, load replacements separately in the title path and retain the world textures.
