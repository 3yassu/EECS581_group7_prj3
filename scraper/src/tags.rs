//! File:           tags.rs
//! Description:    SiteTags struct
//! Programmer:     Sean Crosby
//! Created:        2026-11-18
//!
//! # Revisions
//! - Sean Crosby    2026-11-20 Successful extraction
//! - Sean Crosby    2026-12-05 Add support for more sites


/// Tags associated with a sepcific website
pub struct SiteTags {
	pub title_start: &'static str,
	pub title_end: &'static str,
	pub time_start: &'static str,
	pub time_end: &'static str,
	pub ingredients_start: &'static str,
	pub ingredients_end: &'static str,
	pub servings_start: &'static str,
	pub servings_end: &'static str,
	pub ingredient_item_start: &'static str,
	pub ingredient_item_end: &'static str,
	// [quantity_start, quantity_end, unit_start, unit_end, name_start, name_end]; an empty start tag skips that field,
	// an empty end tag runs to the end of the item.
	pub ingredients_tags: [&'static str; 6],
    pub steps_start: &'static str,
    pub steps_end: &'static str,
	// [step_start, step_end]
	pub steps_tags: [&'static str; 2],
}

/// tags: build a list of tags from a URL string's website
///
/// # Preconditions
/// Valid url string
///
/// # Postconditions
/// build and return a vector of associated site stags
///
/// # Errors
/// None
///
/// # Panics
/// Never panics.
pub fn tags(url: &str) -> Vec<SiteTags> {
	let url = url.to_ascii_lowercase();
	let tags = match url.as_str() {
		value if value.contains("allrecipes.com") => Some(SiteTags {
			title_start: "<h1 class=\"article-heading text-headline-400\">",
			title_end: "</h1>",
			time_start: "<div class=\"mm-recipes-details__label\">Total Time:</div>\n<div class=\"mm-recipes-details__value\">",
			time_end: "</div>",
			servings_start: "<div class=\"mm-recipes-details__label\">Servings:</div>\n<div class=\"mm-recipes-details__value\">",
			servings_end: "</div>",
			ingredients_start: "<ul class=\"mm-recipes-structured-ingredients__list\">",
			ingredients_end: "</ul>",
			ingredient_item_start: "mm-recipes-structured-ingredients__list-item",
			ingredient_item_end: "</li>",
			ingredients_tags: [
				"data-ingredient-quantity=\"true\">",
				"</span>",
				"data-ingredient-unit=\"true\">",
				"</span>",
				"data-ingredient-name=\"true\">",
				"</span>",
			],
            steps_start: "class=\"comp mntl-sc-block mntl-sc-block-startgroup mntl-sc-block-group--OL\">",
            steps_end: "</ol>",
			// The block id in the <p> tag varies per recipe, so match on its stable class instead.
			steps_tags: ["class=\"comp mntl-sc-block mntl-sc-block-html\">", "</p>"],
		}),
		value if value.contains("delish.com") => Some(SiteTags {
			title_start: "e1ezi7q60\">",
			title_end: "</h1>",
			time_start: "Total Time: </div>",
			time_end: "</div>",
			servings_start: "Yields: </div>",
			servings_end: "</div>",
			// Each ingredient group (e.g. "Dough", "Filling") is its own list.
			ingredients_start: "<ul class=\"ingredient-lists",
			ingredients_end: "</ul>",
			ingredient_item_start: "e1iy5zmd8\">",
			ingredient_item_end: "</li>",
			// Delish bolds quantity and unit together ("<strong>1/3 cup</strong> whole milk"), so there is no separate unit.
			ingredients_tags: [
				"<strong>",
				"</strong>",
				"",
				"",
				"</strong>",
				"</span>",
			],
			steps_start: "<ul class=\"directions",
			steps_end: "</ul>",
			// Step text follows the decorative "Step N" spans.
			steps_tags: ["e1ge6zcj0\"></span>", "</li>"],
		}),
		value if value.contains("foodnetwork.com") => Some(SiteTags {
			// The page repeats title/time/yield in a hidden print block; the first match is the visible one.
			title_start: "o-AssetTitle__a-HeadlineText\">",
			title_end: "</span>",
			time_start: "m-RecipeInfo__a-Description--Total\">",
			time_end: "</span>",
			servings_start: "Yield:</span>",
			servings_end: "</span>",
			ingredients_start: "<div class=\"o-Ingredients__m-Body\">",
			ingredients_end: "<div class=\"o-Ingredients__m-Footer\">",
			// The exact class excludes the "Deselect All" checkbox row.
			ingredient_item_start: "<p class=\"o-Ingredients__a-Ingredient\">",
			ingredient_item_end: "</p>",
			// Food Network lists each ingredient as one unstructured line, so it all goes in the name.
			ingredients_tags: [
				"",
				"",
				"",
				"",
				"o-Ingredients__a-Ingredient--CheckboxLabel\">",
				"</span>",
			],
			steps_start: "<div class=\"o-Method__m-Body\">",
			steps_end: "</section>",
			steps_tags: ["<li class=\"o-Method__m-Step\">", "</li>"],
		}),
		value if value.contains("bonappetit.com") => Some(SiteTags {
			// Class names are generated per build, so anchor on data-testid attributes and visible labels.
			title_start: "data-testid=\"ContentHeaderHed\"",
			title_end: "</h1>",
			time_start: ">Total Time</p>",
			time_end: "</p>",
			servings_start: ">Yield</p>",
			servings_end: "</p>",
			ingredients_start: "data-testid=\"IngredientList\"",
			// The list's own closing </div> doubles as the last item's end, so stop at the next section instead.
			ingredients_end: "data-testid=\"InstructionsWrapper\"",
			// Each ingredient is a flat <p>amount</p><div>description</div> pair with no wrapper.
			ingredient_item_start: "Amount-",
			ingredient_item_end: "</div>",
			// The description starts with the unit ("cups (219 g) flour"), so there is no separate unit.
			ingredients_tags: [
				"\">",
				"</p>",
				"",
				"",
				"</p>",
				"",
			],
			steps_start: "data-testid=\"InstructionsWrapper\"",
			steps_end: "</ol></div>",
			steps_tags: ["<p>", "</p>"],
		}),
		value if value.contains("thekitchn.com") => Some(SiteTags {
			title_start: "Recipe__title\">",
			title_end: "</h2>",
			// No total time is listed, so read the whole info block and let parse_minutes sum prep + cook.
			time_start: "Recipe__supplementalInfo\">",
			time_end: "</div>",
			servings_start: "Recipe__yieldLabel\"",
			servings_end: "</p>",
			ingredients_start: "Recipe__ingredientsGroups\">",
			ingredients_end: "</section>",
			ingredient_item_start: "data-testid=\"ingredient\">",
			ingredient_item_end: "</li>",
			ingredients_tags: [
				"Recipe__ingredientQuantity\">",
				"</span>",
				"Recipe__ingredientMeasurementUnit\">",
				"</span>",
				"Recipe__ingredientName\">",
				"</span>",
			],
			steps_start: "Recipe__instructionsGroups\">",
			steps_end: "</section>",
			steps_tags: ["Recipe__instructionStepContent\">", "</div>"],
		}),
		// Same Dotdash Meredith platform as Allrecipes.
		value if value.contains("seriouseats.com") => Some(SiteTags {
			title_start: "<h1 class=\"article-heading text-headline-400\">",
			title_end: "</h1>",
			time_start: "<div class=\"mm-recipes-details__label\">Total Time:</div>\n<div class=\"mm-recipes-details__value\">",
			time_end: "</div>",
			servings_start: "<div class=\"mm-recipes-details__label\">Servings:</div>\n<div class=\"mm-recipes-details__value\">",
			servings_end: "</div>",
			ingredients_start: "<ul class=\"mm-recipes-structured-ingredients__list\">",
			ingredients_end: "</ul>",
			ingredient_item_start: "mm-recipes-structured-ingredients__list-item",
			ingredient_item_end: "</li>",
			// Prep notes and metric amounts sit outside the name span ("<name>potatoes</name>, peeled"),
			// so the name runs to the end of the line.
			ingredients_tags: [
				"data-ingredient-quantity=\"true\">",
				"</span>",
				"data-ingredient-unit=\"true\">",
				"</span>",
				"data-ingredient-name=\"true\">",
				"</p>",
			],
			steps_start: "class=\"comp mntl-sc-block mntl-sc-block-startgroup mntl-sc-block-group--OL\">",
			steps_end: "</ol>",
			steps_tags: ["class=\"comp mntl-sc-block mntl-sc-block-html\">", "</p>"],
		}),
		_ => None,
	};

	tags.into_iter().collect()
}
