# Newer versions of a library used by a development

When a development uses a library, look at its recent versions. Check whether they hold something useful for this development that the version of the project does not have. If so, study the impact of the update and tell the user about it (user rule, 2026-12-30: "quand tu fais un développement avec une librairie, regarde les versions récentes voir s'il y a quelque élément qui te serait utile non présent sur la version actuelle. À ce moment, tu regardes l'impact de montée de version et tu m'en parles").

**Why:** code is sometimes written by hand although a newer version of the library already does the work. The user wants to know it, and to decide on the update. It was asked while TASK-266 updated the libraries of 1.10.

**How to apply:**
- when planning an increment that relies on a library (Rust crate or npm package), compare the version of the project with the published ones, and read the release notes between the two;
- nothing useful for the development: no update, go on with the present version;
- something useful: study the impact before writing the code. Look at the breaking changes that touch what the project uses, the new indirect libraries (age, author, licence), a pre-release version among them, and the result of a build and of the tests in a throwaway copy;
- then present it to the user through the question dialog (`questions-through-the-ui.md`): what the new version brings here, from which version to which one, the impact, and a recommendation. Never update without the answer;
- an update accepted gets its own commit, apart from the code that uses it;
- give this rule to the developers with each increment that relies on a library: they report what they find, they do not update by themselves.

My interpretation: the rule covers the libraries that the development really uses, not a review of all of them at each task.
