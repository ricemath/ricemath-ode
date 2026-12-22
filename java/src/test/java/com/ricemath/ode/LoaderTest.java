package com.ricemath.ode;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.TimeUnit;
import java.util.jar.JarEntry;
import java.util.jar.JarOutputStream;

/** Tests each loader choice in an isolated JVM, including jar extraction. */
public final class LoaderTest {
    private LoaderTest() {}
    private static String run(String property,String env,String libraryPath,String cp,boolean success) throws Exception {
        var args=new ArrayList<>(List.of("java","-XX:-UsePerfData","--enable-native-access=ALL-UNNAMED","-Djava.library.path="+libraryPath));
        if(property!=null)args.add("-Dricemath.ode.lib="+property);
        args.addAll(List.of("-cp",cp,LoaderTest.class.getName(),"probe"));
        var builder=new ProcessBuilder(args).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_ODE_LIB");
        if(env!=null)builder.environment().put("RICEMATH_ODE_LIB",env);
        var p=builder.start();
        if(!p.waitFor(10,TimeUnit.SECONDS)){p.destroyForcibly();throw new AssertionError("loader timed out");}
        String result=new String(p.getInputStream().readAllBytes(),java.nio.charset.StandardCharsets.UTF_8);
        BindingTest.check((p.exitValue()==0)==success,"loader exit: "+result);
        if(success)BindingTest.check(result.strip().equals(Ode.version()),"loaded version");
        return result;
    }
    /** Runs the loader choices, or a child probe.
     * @param args probe to load and print only the version
     * @throws Exception if a check fails
     */
    public static void main(String[] args) throws Exception {
        if(args.length>0){System.out.println(Ode.version());return;}
        Path lib=Path.of(System.getProperty("ricemath.ode.lib")).toAbsolutePath();
        String cp=Path.of("target/java/classes").toAbsolutePath().toString();
        String bad=Path.of("target/java/not-a-library").toAbsolutePath().toString();
        run(lib.toString(),bad,bad,cp,true);
        run(bad,lib.toString(),bad,cp,true);
        run(null,lib.toString(),bad,cp,true);
        run(null,null,lib.getParent().toString(),cp,true);
        var error=run(bad,null,bad,cp,false);
        BindingTest.check(error.contains("ricemath.ode.lib")&&error.contains(lib.getFileName().toString()),"loader diagnostic");
        Path jar=Path.of("target/java/loader-test.jar").toAbsolutePath();
        try(var out=new JarOutputStream(Files.newOutputStream(jar))){
            try(var files=Files.walk(Path.of(cp))){
                for(var file:files.filter(Files::isRegularFile).toList()){
                    out.putNextEntry(new JarEntry(Path.of(cp).relativize(file).toString().replace(java.io.File.separatorChar,'/')));
                    Files.copy(file,out);out.closeEntry();
                }
            }
            String platform=Native.platform(System.getProperty("os.name"),System.getProperty("os.arch"));
            out.putNextEntry(new JarEntry("native/"));out.closeEntry();
            out.putNextEntry(new JarEntry("native/"+platform+"/"));out.closeEntry();
            out.putNextEntry(new JarEntry("native/"+platform+"/"+lib.getFileName()));Files.copy(lib,out);out.closeEntry();
        }
        run(null,null,bad,jar.toString(),true);
        for(String[] unknown:new String[][]{{"FreeBSD","amd64"},{"Linux","riscv64"}}){
            try{Native.loadFromJar(unknown[0],unknown[1]);BindingTest.check(false,"unknown platform accepted");}
            catch(UnsatisfiedLinkError e){
                String platform=Native.platform(unknown[0],unknown[1]);
                BindingTest.check(e.getMessage().contains(platform!=null?platform:unknown[0]+"-"+unknown[1])&&e.getMessage().contains("ricemath.ode.lib"),"platform diagnostic: "+e.getMessage());
            }
        }
        BindingTest.check("macos-aarch64".equals(Native.platform("Mac OS X","aarch64"))&&"windows-x86_64".equals(Native.platform("Windows 11","amd64")),"platform names");
        System.out.println("Java loader: property, environment, jar, system path, fallback, and failure diagnostic passed");
    }
}
