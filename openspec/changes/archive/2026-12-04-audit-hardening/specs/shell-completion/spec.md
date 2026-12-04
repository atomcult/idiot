# Spec Delta

## ADDED Requirements

### Requirement: Candidates are plain words
Every candidate `idiot __complete` prints SHALL be a plain word: letters,
digits and `. _ / + : = , @ -` only (`:files` aside, which asks the shell
for files). A value from idiot's state or caches with any other character
SHALL NOT be offered. The cache of models, signing keys and validation
sets idiot has seen SHALL record only names made of those characters, so
a store's answer can't put anything else there.

#### Scenario: A cached name a shell would act on
- **WHEN** the cache of a brand's models holds the lines `pi5-model` and `x;touch /tmp/owned`, and the user completes `idiot assertion fetch model <brand> ` with Tab in bash
- **THEN** `pi5-model` is offered and the other line is not

#### Scenario: Never recorded
- **WHEN** the Model Service's answer for a brand names a model `a$(id)` and idiot records what it saw
- **THEN** the cache for that brand doesn't hold that name

#### Scenario: Ordinary names unchanged
- **WHEN** `idiot store channels ce-dummy` showed `latest/stable` and `2.0/edge`, and it runs `idiot __complete store check ce-dummy --channel ''`
- **THEN** both are printed, as before
