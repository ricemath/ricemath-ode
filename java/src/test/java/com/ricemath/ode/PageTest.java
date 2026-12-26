package com.ricemath.ode;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.concurrent.TimeUnit;
import java.util.regex.Pattern;

/** Compiles the exact user-page examples and checks their printed output. */
public final class PageTest {
    private PageTest() {}
    private static String process(List<String> command, Path directory) throws Exception {
        var builder=new ProcessBuilder(command).redirectErrorStream(true);
        if(directory!=null)builder.directory(directory.toFile());
        var p=builder.start();
        if(!p.waitFor(15,TimeUnit.SECONDS)){p.destroyForcibly();throw new AssertionError("Process timeout: "+command);}
        String output=new String(p.getInputStream().readAllBytes(),java.nio.charset.StandardCharsets.UTF_8);
        BindingTest.check(p.exitValue()==0,command+": "+output);return output;
    }
    /** Runs the page's examples and loader checks.
     * @param args unused
     * @throws Exception if compilation or execution fails
     */
    public static void main(String[] args) throws Exception {
        var text=Files.readString(Path.of("java/README.md"));
        var blocks=Pattern.compile("```java\\n(.*?)```",Pattern.DOTALL).matcher(text);
        BindingTest.check(blocks.find(),"complete example");String source=blocks.group(1);
        var path=Path.of("target/java/page").toAbsolutePath();Files.createDirectories(path);
        Files.writeString(path.resolve("Example.java"),source);
        String cp=Path.of("target/java/classes").toAbsolutePath().toString();
        String lib=System.getProperty("ricemath.ode.lib");
        process(List.of("javac","--release","22","-Xlint:all","-Werror","-cp",cp,"Example.java"),path);
        String result=process(List.of("java","-XX:-UsePerfData","--enable-native-access=ALL-UNNAMED","-Dricemath.ode.lib="+lib,"-cp",cp+java.io.File.pathSeparator+path,"Example"),path);
        BindingTest.check(result.strip().equals("y(1) = 0.368"),"example output "+result);
        BindingTest.check(blocks.find(),"error example");source=blocks.group(1);
        Files.writeString(path.resolve("ErrorExample.java"),"import com.ricemath.ode.Ode; public final class ErrorExample { private ErrorExample() {} public static void main(String[] args) {"+source+"}}");
        process(List.of("javac","--release","22","-Xlint:all","-Werror","-cp",cp,"ErrorExample.java"),path);
        result=process(List.of("java","-XX:-UsePerfData","--enable-native-access=ALL-UNNAMED","-Dricemath.ode.lib="+lib,"-cp",cp+java.io.File.pathSeparator+path,"ErrorExample"),path);
        BindingTest.check(result.strip().equals("INVALID_INPUT rtol"),"error output "+result);
        BindingTest.check(blocks.find()&&blocks.group(1).contains("DaeExample"),"dae example");source=blocks.group(1);
        Files.writeString(path.resolve("DaeExample.java"),source);
        process(List.of("javac","--release","22","-Xlint:all","-Werror","-cp",cp,"DaeExample.java"),path);
        result=process(List.of("java","-XX:-UsePerfData","--enable-native-access=ALL-UNNAMED","-Dricemath.ode.lib="+lib,"-cp",cp+java.io.File.pathSeparator+path,"DaeExample"),path);
        BindingTest.check(result.strip().equals("true")&&text.contains("```text\ntrue\n```"),"dae output "+result);
        BindingTest.check(text.contains("## Release notes")&&text.contains("<!-- user-page -->"),"page structure");
        System.out.println("Java user page: both examples compile and print the documented output");
    }
}
