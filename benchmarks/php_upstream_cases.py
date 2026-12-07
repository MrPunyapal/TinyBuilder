"""Task manifest for an independent, pinned PHP retrieval comparison."""

from .excerpt_confirmation_cases import Case, Span


def tasks(name):
    # Gold coordinates were inspected in pinned source before measuring.
    owned, ordinary = TASKS[name]
    for owner, method, path, first, last in owned:
        yield Case(name, f"{name}-{owner.rsplit(chr(92), 1)[-1]}-{method}", "owner",
                   f"Find the definition of {owner}::{method}.", (Span(path, first, last, False),)), (owner, method)
    yield Case(name, f"{name}-manifest", "ordinary", "Read composer.json and identify the package name.",
               (Span("composer.json", 2, 2, False),)), None
    prompt, path, first, last = ordinary
    yield Case(name, f"{name}-source", "ordinary", prompt, (Span(path, first, last, False),)), None


TASKS = {
    "semver": (
        ((r"Composer\Semver\Comparator", "greaterThan", "src/Comparator.php", 26, 29),
         (r"Composer\Semver\Constraint\Bound", "compareTo", "src/Constraint/Bound.php", 76, 96),
         (r"Composer\Semver\VersionParser", "normalize", "src/VersionParser.php", 124, 208)),
        ("Where does the code check whether two constraints intersect?", "src/Intervals.php", 120, 123),
    ),
    "container": (
        ((r"League\Container\Container", "get", "src/Container.php", 126, 129),
         (r"League\Container\Container", "has", "src/Container.php", 142, 163),
         (r"League\Container\Event\EventDispatcher", "getListenersForEvent", "src/Event/EventDispatcher.php", 56, 60)),
        ("Find the event dispatcher function that lists listeners for an event.", "src/Event/EventDispatcher.php", 56, 60),
    ),
    "console": (
        ((r"Symfony\Component\Console\Input\ArrayInput", "getFirstArgument", "Input/ArrayInput.php", 41, 52),
         (r"Symfony\Component\Console\Output\BufferedOutput", "fetch", "Output/BufferedOutput.php", 24, 30),
         (r"Symfony\Component\Console\Application", "find", "Application.php", 787, 899)),
        ("Where does buffered output fetch and clear its buffer?", "Output/BufferedOutput.php", 24, 30),
    ),
    "collections": (
        ((r"Illuminate\Support\Collection", "all", "Collection.php", 77, 80),
         (r"Illuminate\Support\LazyCollection", "all", "LazyCollection.php", 122, 129),
         (r"Illuminate\Support\Arr", "get", "Arr.php", 497, 524)),
        ("Find how the lazy collection returns all its items.", "LazyCollection.php", 122, 129),
    ),
    "phpdotenv": (
        ((r"Dotenv\Dotenv", "safeLoad", "src/Dotenv.php", 234, 242),
         (r"Dotenv\Validator", "isInteger", "src/Validator.php", 83, 91),
         (r"Dotenv\Repository\Adapter\ArrayAdapter", "read", "src/Repository/Adapter/ArrayAdapter.php", 46, 49)),
        ("Where does safe load handle a missing dotenv file?", "src/Dotenv.php", 234, 242),
    ),
    "framework": (
        ((r"Illuminate\Config\Repository", "get", "src/Illuminate/Config/Repository.php", 51, 58),
         (r"Illuminate\Cache\Repository", "get", "src/Illuminate/Cache/Repository.php", 129, 155),
         (r"Illuminate\Testing\TestResponse", "json", "src/Illuminate/Testing/TestResponse.php", 1305, 1308)),
        ("Find how the configuration repository gets a key or returns its default.", "src/Illuminate/Config/Repository.php", 51, 58),
    ),
}
