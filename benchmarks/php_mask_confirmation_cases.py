"""Independent PHP confirmation for the combined scoring and mask candidate."""
from .excerpt_confirmation_cases import Case, Span

PINS = {
    "collections": ("doctrine/collections", "2eb07e5953eed811ce1b309a7478a3b236f2273d", "MIT"),
    "commonmark": ("thephpleague/commonmark", "6fbb36d44824ed4091adbcf4c7d4a3923cdb3405", "BSD-3-Clause"),
    "amqp": ("php-amqplib/php-amqplib", "738a73eb0019b6c99d9bc25d7a0c0dd8f56a5199", "LGPL-2.1-or-later"),
    "nette": ("nette/utils", "e67c4061eb40b9c113b218214e42cb5a0dda28f2", ("BSD-3-Clause", "GPL-2.0-only", "GPL-3.0-only")),
}
TREE_SHA256 = {
    "collections": "11f67e409fdf9eec1c371daddef2ba7519d7b64022ce5f6cd5ae12728accc94d",
    "commonmark": "9e40ecfcb53a89b7655343ac93c4630d32e3e81564a4cfe6828975cdd6eedf76",
    "amqp": "6f1f4297f0a7937ea1e5a3859d163b63baee8645c7fa971a56c31cd95f86ba94",
    "nette": "24302a0b49f901b95125e88aa942f9a7b64d8da81a76b2b67eddede9f8f2119c",
}
METHODS = {
    "collections": (
        (r"Doctrine\Common\Collections\AbstractLazyCollection", "contains", "src/AbstractLazyCollection.php", 66, 71),
        (r"Doctrine\Common\Collections\ArrayCollection", "matching", "src/ArrayCollection.php", 451, 481),
        (r"Doctrine\Common\Collections\Expr\ClosureExpressionVisitor", "getObjectFieldValue", "src/Expr/ClosureExpressionVisitor.php", 43, 97),
    ),
    "commonmark": (
        (r"League\CommonMark\CommonMarkConverter", "getEnvironment", "src/CommonMarkConverter.php", 40, 45),
        (r"League\CommonMark\Environment\Environment", "getRenderersForClass", "src/Environment/Environment.php", 208, 230),
        (r"League\CommonMark\Delimiter\DelimiterStack", "processDelimiters", "src/Delimiter/DelimiterStack.php", 235, 333),
    ),
    "amqp": (
        (r"PhpAmqpLib\Channel\AbstractChannel", "getProtocolVersion", "PhpAmqpLib/Channel/AbstractChannel.php", 131, 140),
        (r"PhpAmqpLib\Channel\AMQPChannel", "queue_bind", "PhpAmqpLib/Channel/AMQPChannel.php", 572, 600),
        (r"PhpAmqpLib\Wire\AMQPReader", "read_value", "PhpAmqpLib/Wire/AMQPReader.php", 357, 427),
    ),
    "nette": (
        (r"Nette\Iterators\CachingIterator", "count", "src/Iterators/CachingIterator.php", 100, 109),
        (r"Nette\Utils\Image", "calculateCutout", "src/Utils/Image.php", 508, 546),
        (r"Nette\Utils\Reflection", "parseUseStatements", "src/Utils/Reflection.php", 217, 302),
    ),
}
DOCUMENTATION = {
    "collections": ("What abstraction is this package described as providing in its README?", "README.md", 6),
    "commonmark": ("Which Markdown standards does the README say the parser supports?", "README.md", 15),
    "amqp": ("Which protocol does the README describe as implemented in pure PHP?", "README.md", 12),
    "nette": ("Which class does the README list for finding files and directories?", "readme.md", 18),
}


def tasks(name):
    for owner, method, path, first, last in METHODS[name]:
        short_owner = owner.rsplit("\\", 1)[-1]
        yield Case(name, f"{name}-{short_owner}-{method}", "owner", f"Find the definition of {owner}::{method}.",
                   (Span(path, first, last, False),)), (owner, method)
    yield Case(name, f"{name}-manifest", "ordinary", "Read composer.json and identify the package name.",
               (Span("composer.json", 2, 2, False),)), None
    prompt, path, line = DOCUMENTATION[name]
    yield Case(name, f"{name}-documentation", "ordinary", prompt,
               (Span(path, line, line, True),)), None
