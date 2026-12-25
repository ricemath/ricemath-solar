package main;

use 5.020;
use strict;
use warnings;
use Test2::V0;
use Carp    qw(croak);
use FindBin qw($Bin);

plan( skip_all => 'repository checkout required' ) if !-e "$Bin/../../.git";
use Math::RiceMath::Solar ();

# Parse a number of the reference file, including nan and inf.
sub read_number {
    my ($text) = @_;
    return 9**9**9           if $text =~ /\A\+?inf\z/xms;
    return -9**9**9          if $text eq '-inf';
    return 9**9**9 / 9**9**9 if $text eq 'nan';
    return $text + 0;
}

# Given the Perez reference files, when each row is replayed, then values agree within k eps scale
# and each invalid row throws the named error.
my ( $valid, $invalid ) = ( 0, 0 );
for my $single ( 0, 1 ) {
    my $file = "$Bin/../../tests/data/perez_sky_diffuse" . ( $single ? '_f32' : q{} ) . '.tsv';
    my $eps  = 2**( $single ? -23 : -52 );
    open my $in, '<', $file or croak "Cannot read $file: $!";
    my @lines = <$in>;
    close $in or croak "Cannot close $file: $!";
    for my $line (@lines) {
        chomp $line;
        next if $line =~ /\A(?:\#|function)/xms;
        my @c    = split /\t/xms, $line, -1;
        my @args = map { read_number($_) } @c[ 1 .. 8 ];
        my $part = $c[9];
        my $call = sub {
            if ( $part eq q{-} ) {
                my $name = 'Math::RiceMath::Solar::perez_sky_diffuse' . ( $single ? '_f32' : q{} );
                no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Name built from the row.
                return &{$name}(@args);
            }
            my $name = 'Math::RiceMath::Solar::perez_components' . ( $single ? '_f32' : q{} );
            no strict 'refs';        ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Name built from the row.
            my $parts = &{$name}(@args);
            return $parts->{ (qw(isotropic circumsolar horizon))[$part] };
        };
        if ( $c[10] eq q{-} ) {
            my $y = $call->();
            ok( abs( $y - $c[11] ) <= $c[13] * $eps * $c[12], "perez row: $line" )
                or diag("got $y");
            $valid++;
        }
        else {
            my $error = dies { $call->() };
            my $class = $c[10] eq 'NoValue' ? 'NoValue' : 'InvalidInput';
            like( ref $error, qr/\Q$class\E/xms, "perez error: $line" );
            $invalid++;
        }
    }
}
ok( $valid > 200 && $invalid > 0, "rows replayed: $valid valid, $invalid invalid" );

# Given a bad tilt, when perez_sky_diffuse runs, then it throws InvalidInput naming the input.
my $error
    = dies { Math::RiceMath::Solar::perez_sky_diffuse( 200, 180, 40, 150, 800, 100, 1361, 1.3 ) };
is( $error->field, 'surface_tilt', 'field names the bad input' );
done_testing;
1;
