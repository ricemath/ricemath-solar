<?php

declare(strict_types=1);

// The page php/README.md: no placeholder, a line for each method, and the example gives the output of the page.

require __DIR__ . '/support.php';

use RiceMath\Solar\Bulk;
use RiceMath\Solar\Solar;

$path = repoRoot() . '/php/README.md';
$page = (string) file_get_contents($path);

check(!in_array('<!-- package: in preparation -->', explode("\n", $page), true), 'the page still says in preparation');
check(in_array('## Release notes', explode("\n", $page), true), 'no Release notes section');
foreach (['Maven Central', 'Packagist', 'NuGet', 'composer require ricemath/'] as $text) {
    check(!str_contains($page, $text) || str_contains($page, 'not on ' . $text), "the page speaks of $text");
}

// Given each public method of the package, when the page is read, then the table has a line for it.
$classes = [Solar::class, Bulk::class];
foreach ($classes as $class) {
    $short = substr($class, strrpos($class, '\\') + 1);
    foreach ((new ReflectionClass($class))->getMethods() as $method) {
        if (!$method->isPublic() || !$method->isStatic()) {
            continue;
        }
        $name = $method->getName();
        $found = $class === Bulk::class
            ? str_contains($page, "| `Bulk::$name` |")
            : preg_match('~^\|.*`' . preg_quote($name, '~') . '`~m', $page) === 1;
        check($found, "$short::$name has no line in the table of the page");
    }
}

// Given a batch function of the Rust crate, when the page maps it to a bulk call, then the function exists.
preg_match_all("~`Bulk::call\\('(\\w+)'~", $page, $batch);
check($batch[1] !== [], 'the page maps no batch function to a bulk call');
foreach ($batch[1] as $name) {
    check(Bulk::functionId($name) >= 0, "no bulk function $name");
}

// Given the example of the page, when it runs, then its output is the output of the page.
check(preg_match('~## Complete example.*?```php\n(.*?)```.*?The output is:\s*```text\n(.*?)```~s', $page, $match) === 1, 'no example and output on the page');
$folder = repoRoot() . '/target/php';
if (!is_dir($folder)) {
    mkdir($folder, 0777, true);
}
$script = $folder . '/example.php';
file_put_contents($script, $match[1]);
$process = proc_open(
    [PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=-1', $script],
    [1 => ['pipe', 'w'], 2 => ['pipe', 'w']],
    $pipes,
    repoRoot(),
);
check(is_resource($process), 'cannot start php');
$out = (string) stream_get_contents($pipes[1]);
$err = (string) stream_get_contents($pipes[2]);
$code = proc_close($process);
check($code === 0, "the example exits with $code: $err");
check($err === '', "the example wrote a message: $err");
check($out === $match[2], "the output of the example differs.\nPage:\n{$match[2]}Actual:\n$out");

echo "page ok\n";
