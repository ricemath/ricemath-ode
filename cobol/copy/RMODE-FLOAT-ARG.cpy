      *> A float that a CALL passes BY VALUE. GnuCOBOL calls the C function without a prototype,
      *> so C widens a COMP-1 argument to double and the library reads wrong bits. The fix is to
      *> pass a COMP-2 item whose first 4 bytes are the float. Copy this book once for each such
      *> argument, with REPLACING ==:N:== BY ==NAME==. Move the value to NAME, pass NAME-ARG.
      *> This holds on a little-endian system (x86-64, ARM64).
       01 :N:-PAIR.
          05 :N:       COMP-1.
          05 FILLER    PIC X(4) VALUE LOW-VALUES.
       01 :N:-ARG REDEFINES :N:-PAIR COMP-2.
