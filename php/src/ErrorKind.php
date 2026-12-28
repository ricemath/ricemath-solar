<?php

declare(strict_types=1);

namespace RiceMath\Solar;

/** The kind of an error. The numbers 1 to 5 are the kinds of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case NoValue = 2;
    case NullPointer = 3;
    case Panic = 4;
    case UnknownError = 5;
    /** The C library could not be loaded. */
    case LibraryNotLoaded = 100;
    /** An argument was wrong before the C library was called, for example an array of the wrong length. */
    case BadArgument = 101;
}
