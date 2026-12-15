package main;

use 5.020;
use strict;
use warnings;
use Test2::V0;
use Carp       qw(croak);
use Cwd        qw(abs_path);
use File::Find qw(find);
use File::Spec;
use File::Temp qw(tempfile);
use FindBin    qw($Bin);
use Pod::Checker;

my $root = abs_path("$Bin/..");
my $lib  = File::Spec->catdir( $root, 'lib' );
my $main = File::Spec->catfile( $lib, 'Math', 'RiceMath', 'Solar.pm' );

sub slurp {
    my ($path) = @_;
    open my $handle, '<:encoding(UTF-8)', $path or croak "Cannot read $path: $!";
    local $/ = undef;
    my $text = <$handle>;
    close $handle or croak "Cannot close $path: $!";
    return $text;
}

# Every module under lib/ has clean POD.
my @modules;
find( { no_chdir => 1, wanted => sub { push @modules, $File::Find::name if /[.]pm\z/xms } }, $lib );
ok( scalar @modules, 'found modules under lib/' );
for my $path ( sort @modules ) {
    my $checker = Pod::Checker->new( -warnings => 2 );
    my $report  = q{};
    open my $log, '>', \$report or croak "Cannot open report buffer: $!";
    $checker->parse_from_file( $path, $log );
    close $log or croak "Cannot close report buffer: $!";
    is( [ $checker->num_errors, $checker->num_warnings ],
        [ 0,                    0 ],
        "Pod::Checker is clean for $path"
    ) or diag($report);
}

# The main module has the 13 CPAN sections in order, and the home page link.
my $source = slurp($main);
my @heads  = $source =~ /^=head1[ ]+(.+?)[ ]*$/xmsg;
is( \@heads,
    [   'NAME',                      'VERSION',  'SYNOPSIS',  'DESCRIPTION',
        'INSTALLATION',              'EXPORTS',  'FUNCTIONS', 'ERRORS',
        'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',   'AUTHOR',
        'COPYRIGHT AND LICENSE',
    ],
    'the 13 =head1 sections are present and in order'
);
like( $source, qr{https://justanyone[.]com}xms,
    'the license section names https://justanyone.com' );

# Every exportable function has a non-empty =head2 section.
require Math::RiceMath::Solar;
my @exports = @Math::RiceMath::Solar::EXPORT_OK;
ok( scalar @exports, 'EXPORT_OK is not empty' );
my %docs;
my $pod = $source =~ s/\A.*?^__END__\n//xmsr;
while ( $pod =~ /^=head2[ ]+(\S+)[ ]*\n(.*?)(?=^=(?:head|cut)|\z)/xmsg ) {
    $docs{$1} = $2;
}
for my $name ( sort @exports ) {
    ok( defined $docs{$name} && $docs{$name} =~ /\S/xms, "POD documents $name" );
}

# The SYNOPSIS runs and prints something useful.
my ($synopsis_text) = $pod =~ /^=head1[ ]+SYNOPSIS\n(.*?)(?=^=head1)/xms;
my @code            = ( $synopsis_text // q{} ) =~ /^[ ]{4}(.*)$/xmg;
my $snippet         = join "\n", @code;
like( $snippet, qr/use[ ]Math::RiceMath::Solar[ ]qw[(]/xms, 'SYNOPSIS imports functions' );
unlike( $snippet, qr/\A\s*print[^\n]*[\$]VERSION/xms, 'SYNOPSIS does not just print $VERSION' );

subtest 'SYNOPSIS runs' => sub {
    my $probe = eval { Math::RiceMath::Solar::relative_air_mass(30); 1 };
    my $error = $@;
    if ( !$probe && ref $error && $error->isa('Math::RiceMath::Solar::Error::LibraryNotFound') ) {
        plan( skip_all => 'native library is not present' ) if !defined $ENV{RICEMATH_SOLAR_LIB};
    }
    my ( $fh, $script ) = tempfile( 'synopsis-XXXXXX', SUFFIX => '.pl', TMPDIR => 1, UNLINK => 1 );
    print {$fh} $snippet, "\n" or croak "Cannot write $script: $!";
    close $fh or croak "Cannot close $script: $!";
    open my $run, '-|', $^X, "-I$lib", $script or croak "Cannot run $script: $!";
    my $output = do { local $/ = undef; <$run> };
    my $closed = close $run;
    ok( $closed, 'SYNOPSIS exits 0' );
    like( $output // q{}, qr/\S/xms, 'SYNOPSIS prints output' );
    unlike(
        $output // q{},
        qr/\A\s*v?\d+[.]\d+[.]\d+\s*\z/xms,
        'SYNOPSIS output is not only a version'
    );
    return;
};

# Changes mentions the current version.
my $changes = File::Spec->catfile( $root, 'Changes' );
ok( -f $changes, 'Changes exists' );
my $version = $Math::RiceMath::Solar::VERSION =~ s/\Av//xmsr;
like( slurp($changes), qr/^v?\Q$version\E\b/xms, "Changes mentions version $version" );

done_testing;
1;
