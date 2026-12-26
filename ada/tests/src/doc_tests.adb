with Ada.Characters.Handling;
with Ada.Containers.Vectors;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with Example_Lines;

package body Doc_Tests is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;

   package Line_Vectors is new
     Ada.Containers.Vectors (Positive, Unbounded_String);
   subtype Line_Vector is Line_Vectors.Vector;

   Doc_Path : constant String := "../docs/ada.md";

   --  The modules whose functions the page must describe. The root package
   --  and the helper packages hold no public model function.
   Modules : constant array (1 .. 12) of Unbounded_String :=
     [To_Unbounded_String ("cell_temperature"),
      To_Unbounded_String ("clearsky"),
      To_Unbounded_String ("decomposition"),
      To_Unbounded_String ("disc"),
      To_Unbounded_String ("geometry"),
      To_Unbounded_String ("iam"),
      To_Unbounded_String ("position"),
      To_Unbounded_String ("single_diode"),
      To_Unbounded_String ("spa_geocentric"),
      To_Unbounded_String ("spa_topocentric"),
      To_Unbounded_String ("time"),
      To_Unbounded_String ("transposition")];

   --  Helper functions that the Rust crate does not export.
   function Is_Helper (Name : String) return Boolean
   is (Name in "Limit" | "Equation_Of_Time");

   Collected : Line_Vector;

   procedure Read_Lines (Path : String; Result : out Line_Vector);
   function Block_After
     (Doc : Line_Vector; Marker : String) return Line_Vector;
   function Function_Name (Line : String) return String;
   function Is_Fence (Text : String) return Boolean;
   procedure Collect (Line : String);
   procedure Compare (Label : String; Expected, Actual : Line_Vector);
   procedure Test_Example_Code (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Example_Output (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Function_Sections
     (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Alire_Fields (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Read_Lines (Path : String; Result : out Line_Vector) is
      File : Ada.Text_IO.File_Type;
   begin
      Result.Clear;
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (To_Unbounded_String (Ada.Text_IO.Get_Line (File)));
      end loop;
      Ada.Text_IO.Close (File);
   end Read_Lines;

   function Is_Fence (Text : String) return Boolean
   is (Text'Length >= 3 and then Text (Text'First .. Text'First + 2) = "```");

   --  The lines of the fenced block that follows the marker line.
   function Block_After (Doc : Line_Vector; Marker : String) return Line_Vector
   is
      Result : Line_Vector;
      Found  : Boolean := False;
      Inside : Boolean := False;
   begin
      for Line of Doc loop
         declare
            Text : constant String := To_String (Line);
         begin
            if Inside then
               exit when Is_Fence (Text);
               Result.Append (Line);
            elsif Found then
               Inside := Is_Fence (Text);
            else
               Found := Text = Marker;
            end if;
         end;
      end loop;
      return Result;
   end Block_After;

   procedure Collect (Line : String) is
   begin
      Collected.Append (To_Unbounded_String (Line));
   end Collect;

   procedure Compare (Label : String; Expected, Actual : Line_Vector) is
   begin
      for I in
        1 .. Natural'Max (Natural (Expected.Length), Natural (Actual.Length))
      loop
         declare
            Left  : constant String :=
              (if I <= Natural (Expected.Length)
               then To_String (Expected.Element (I))
               else "<missing>");
            Right : constant String :=
              (if I <= Natural (Actual.Length)
               then To_String (Actual.Element (I))
               else "<missing>");
         begin
            Assert
              (Left = Right,
               "docs/ada.md "
               & Label
               & " line"
               & Integer'Image (I)
               & " differs: page has '"
               & Left
               & "', program has '"
               & Right
               & "'");
         end;
      end loop;
   end Compare;

   --  The name after "function " in a declaration line, or "".
   function Function_Name (Line : String) return String is
      Text : constant String :=
        Ada.Strings.Fixed.Trim (Line, Ada.Strings.Both);
      Key  : constant String := "function ";
   begin
      if Text'Length <= Key'Length
        or else Text (Text'First .. Text'First + Key'Length - 1) /= Key
      then
         return "";
      end if;
      declare
         Rest : constant String := Text (Text'First + Key'Length .. Text'Last);
         Last : Natural := Rest'First;
      begin
         while Last <= Rest'Last
           and then (Ada.Characters.Handling.Is_Alphanumeric (Rest (Last))
                     or else Rest (Last) = '_')
         loop
            Last := Last + 1;
         end loop;
         return Rest (Rest'First .. Last - 1);
      end;
   end Function_Name;

   procedure Test_Example_Code (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Doc, Code : Line_Vector;
   begin
      Read_Lines (Doc_Path, Doc);
      Read_Lines ("examples/example_lines.adb", Code);
      Assert
        (not Block_After (Doc, "<!-- example-code -->").Is_Empty,
         "docs/ada.md has no example code block");
      Compare ("code", Block_After (Doc, "<!-- example-code -->"), Code);
   end Test_Example_Code;

   procedure Test_Example_Output (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Doc : Line_Vector;
   begin
      Read_Lines (Doc_Path, Doc);
      Collected.Clear;
      Example_Lines.Run (Collect'Access);
      Assert
        (not Block_After (Doc, "<!-- example-output -->").Is_Empty,
         "docs/ada.md has no example output block");
      Compare
        ("output", Block_After (Doc, "<!-- example-output -->"), Collected);
   end Test_Example_Output;

   procedure Test_Function_Sections
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Doc, Source : Line_Vector;
      Count       : Natural := 0;
   begin
      Read_Lines (Doc_Path, Doc);
      for Module of Modules loop
         Read_Lines
           ("src/ricemath_solar-" & To_String (Module) & ".ads", Source);
         for Line of Source loop
            declare
               Name : constant String := Function_Name (To_String (Line));
            begin
               if Name /= "" and then not Is_Helper (Name) then
                  Count := Count + 1;
                  Assert
                    (Doc.Contains (To_Unbounded_String ("### " & Name)),
                     "docs/ada.md has no section for " & Name);
               end if;
            end;
         end loop;
      end loop;
      Assert (Count >= 50, "too few public functions found");
   end Test_Function_Sections;

   procedure Test_Alire_Fields (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Fields : constant array (1 .. 8) of Unbounded_String :=
        [To_Unbounded_String ("description = "),
         To_Unbounded_String ("long-description = "),
         To_Unbounded_String ("website = "),
         To_Unbounded_String ("authors = [""Kevin J. Rice""]"),
         To_Unbounded_String
           ("maintainers = [""Kevin J. Rice <info@ricemath.com>""]"),
         To_Unbounded_String ("licenses = "),
         To_Unbounded_String ("tags = "),
         To_Unbounded_String ("maintainers-logins = [""justanyone""]")];
      Toml   : Line_Vector;
   begin
      Read_Lines ("alire.toml", Toml);
      for Field of Fields loop
         declare
            Key   : constant String := To_String (Field);
            Found : Boolean := False;
         begin
            for Line of Toml loop
               declare
                  Text : constant String := To_String (Line);
               begin
                  if Text'Length >= Key'Length
                    and then Text (Text'First .. Text'First + Key'Length - 1)
                             = Key
                  then
                     Found := True;
                     if Key = "description = " then
                        Assert
                          (Text'Length - Key'Length - 2 <= 72,
                           "alire.toml description is over 72 characters");
                     end if;
                  end if;
               end;
            end loop;
            Assert (Found, "alire.toml lacks the field " & Key);
         end;
      end loop;
   end Test_Alire_Fields;

   overriding
   function Name (T : Doc_Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ada user page");
   end Name;

   overriding
   procedure Register_Tests (T : in out Doc_Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Example_Code'Access, "Page code equals the example file");
      Register_Routine
        (T, Test_Example_Output'Access, "Page output equals the example");
      Register_Routine
        (T,
         Test_Function_Sections'Access,
         "Every public function has a section");
      Register_Routine
        (T, Test_Alire_Fields'Access, "Alire index fields are present");
   end Register_Tests;
end Doc_Tests;
