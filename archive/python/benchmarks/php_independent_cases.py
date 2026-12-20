"""Fresh upstream PHP source lineages for byte-budget confirmation."""

from .excerpt_confirmation_cases import Case, Span


PINS = {
    "psr7": ("guzzle/psr7", "21dc724a0583619cd1652f673303492272778051", "MIT"),
    "monolog": ("Seldaek/monolog", "10d85740180ecba7896c87e06a166e0c95a0e3b6", "MIT"),
    "parser": ("nikic/PHP-Parser", "447a020a1f875a434d62f2a401f53b82a396e494", "BSD-3-Clause"),
    "twig": ("twigphp/Twig", "3468920399451a384bef53cf7996965f7cd40183", "BSD-3-Clause"),
}

TREE_SHA256 = {
    "psr7": "31bcce45b73fe9a5cbb0724f20281ad0717552efd6e5dab821951297c61f48a1",
    "monolog": "b3002fd68ac3b8a7cfd33c0d609fbd723c5099ad63f154303a84e7bb625cdfca",
    "parser": "169bbbb3016dac400770fc09e65c1eaae220042cb60988e93573bdb2a1c180f8",
    "twig": "07eed17aba6c151bc04f20c408662c238e03533b15ea8fd51e9dc0cd4f6a5ec6",
}

# Each project has a short, two medium and one long directly declared method.
# Coordinates include the declaration and closing brace.
METHODS = {
    "psr7": (
        (r"GuzzleHttp\Psr7\Stream", "getContents", "src/Stream.php", 95, 106),
        (r"GuzzleHttp\Psr7\Uri", "parse", "src/Uri.php", 106, 132),
        (r"GuzzleHttp\Psr7\UriResolver", "resolve", "src/UriResolver.php", 58, 105),
        (r"GuzzleHttp\Psr7\Utils", "modifyRequest", "src/Utils.php", 159, 226),
    ),
    "monolog": (
        (r"Monolog\Logger", "getName", "src/Monolog/Logger.php", 184, 187),
        (r"Monolog\Handler\RotatingFileHandler", "rotate", "src/Monolog/Handler/RotatingFileHandler.php", 120, 160),
        (r"Monolog\Formatter\LineFormatter", "formatException", "src/Monolog/Formatter/LineFormatter.php", 255, 288),
        (r"Monolog\Handler\StreamHandler", "write", "src/Monolog/Handler/StreamHandler.php", 134, 193),
    ),
    "parser": (
        (r"PhpParser\ParserFactory", "createForVersion", "lib/PhpParser/ParserFactory.php", 14, 24),
        (r"PhpParser\Lexer", "postprocessTokens", "lib/PhpParser/Lexer.php", 69, 115),
        (r"PhpParser\PrettyPrinterAbstract", "printFormatPreserving", "lib/PhpParser/PrettyPrinterAbstract.php", 556, 582),
        (r"PhpParser\NodeTraverser", "traverseArray", "lib/PhpParser/NodeTraverser.php", 181, 269),
    ),
    "twig": (
        (r"Twig\Compiler", "getSource", "src/Compiler.php", 42, 45),
        (r"Twig\Environment", "createTemplate", "src/Environment.php", 446, 466),
        (r"Twig\Template", "yieldBlock", "src/Template.php", 412, 458),
        (r"Twig\Loader\FilesystemLoader", "findTemplate", "src/Loader/FilesystemLoader.php", 176, 235),
    ),
}

DOCUMENTATION = {
    "psr7": ("According to the project documentation, what is LimitStream used for?",
             "README.md", 176, 178),
    "monolog": ("What does the documentation say about support for PSR-3 log levels?",
                "README.md", 19, 20),
    "parser": ("Which pretty printing feature does the project overview list for code transformations?",
               "README.md", 210, 210),
    "twig": ("Which template languages inspired Twig's syntax according to the project overview?",
             "README.rst", 6, 7),
}


def tasks(name):
    for owner, method, path, first, last in METHODS[name]:
        display_owner = owner.rsplit("\\", 1)[-1]
        yield Case(name, f"{name}-{display_owner}-{method}", "owner",
                   f"Find the definition of {owner}::{method}.",
                   (Span(path, first, last, False),)), (owner, method)
    yield Case(name, f"{name}-manifest", "ordinary",
               "Read composer.json and identify the package name.",
               (Span("composer.json", 2, 2, False),)), None
    prompt, path, first, last = DOCUMENTATION[name]
    yield Case(name, f"{name}-documentation", "ordinary", prompt,
               (Span(path, first, last, True),)), None
