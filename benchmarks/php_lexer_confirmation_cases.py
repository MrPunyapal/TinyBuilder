"""Fresh PHP source pins for guarded lexer confirmation."""

from .excerpt_confirmation_cases import Case, Span


PINS = {
    "uuid": ("ramsey/uuid", "fdf4dd4e2ff1813111bd0ad58d7a1ddbb5b56c28", "MIT"),
    "math": ("brick/math", "fc7ed316430118cc7836bf45faff18d5dfc8de04", "MIT"),
    "phpdoc": ("phpstan/phpdoc-parser", "9b30d6fd026b2c132b3985ce6b23bec09ab3aa68", "MIT"),
    "mailer": ("PHPMailer/PHPMailer", "bf74d75a1fde6beaa34a0ddae2ec5fce0f72a144", "LGPL-2.1-only"),
}
TREE_SHA256 = {
    "uuid": "574411da9a2dc5222b48c70152634bc0373902b5827400522826b9516d73e6a5",
    "math": "d91ec219187591f35605b24291c199a5eee053a57b7987ee2bef94403a5daa4d",
    "phpdoc": "321a428a9364d58440602d8f424c456c863cc8bbd3448b70bd66975f34b783eb",
    "mailer": "b589c8a88881b587fc6570f16953a88806a75d1dbe00ed92dddac3ed252acc96",
}

# Short, medium and long method per repository, each in a separate class.
METHODS = {
    "uuid": (
        (r"Ramsey\Uuid\UuidFactory", "getCodec", "src/UuidFactory.php", 91, 94),
        (r"Ramsey\Uuid\Converter\Time\PhpTimeConverter", "splitTime", "src/Converter/Time/PhpTimeConverter.php", 125, 163),
        (r"Ramsey\Uuid\Generator\DceSecurityGenerator", "generate", "src/Generator/DceSecurityGenerator.php", 62, 132),
    ),
    "math": (
        (r"Brick\Math\BigRational", "zero", "src/BigRational.php", 97, 110),
        (r"Brick\Math\BigDecimal", "dividedBy", "src/BigDecimal.php", 233, 257),
        (r"Brick\Math\BigInteger", "fromBase", "src/BigInteger.php", 71, 121),
    ),
    "phpdoc": (
        (r"PHPStan\PhpDocParser\Parser\TokenIterator", "getContentBetween", "src/Parser/TokenIterator.php", 55, 67),
        (r"PHPStan\PhpDocParser\Parser\TypeParser", "parse", "src/Parser/TypeParser.php", 33, 64),
        (r"PHPStan\PhpDocParser\Parser\PhpDocParser", "parseText", "src/Parser/PhpDocParser.php", 193, 241),
    ),
    "mailer": (
        (r"PHPMailer\PHPMailer\DSNConfigurator", "configure", "src/DSNConfigurator.php", 60, 67),
        (r"PHPMailer\PHPMailer\SMTP", "startTLS", "src/SMTP.php", 484, 512),
        (r"PHPMailer\PHPMailer\PHPMailer", "parseAddresses", "src/PHPMailer.php", 1246, 1322),
    ),
}
DOCUMENTATION = {
    "uuid": ("What kinds of identifiers does this PHP library generate according to its overview?",
             "README.md", 16, 17),
    "math": ("What does the changelog say the decimal precision method returns?",
             "CHANGELOG.md", 26, 26),
    "phpdoc": ("How does the library represent PHPDoc comments according to the project overview?",
               "README.md", 10, 10),
    "mailer": ("Which SMTP authentication mechanisms are listed in the project documentation?",
               "README.md", 25, 25),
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
