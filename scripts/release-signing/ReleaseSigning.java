// Makes the keys that sign the app's releases, and signs a release with them, on
// the release manager's computer and never in CI (ADR 0023). Needs Java 25 or later
// and Google's apksig library: start it with create-keys.cmd or sign-release.cmd.

import com.android.apksig.ApkSigner;
import com.android.apksig.ApkVerifier;
import com.android.apksig.SigningCertificateLineage;
import com.android.apksig.apk.ApkUtils;
import java.awt.Desktop;
import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.net.URI;
import java.net.URLEncoder;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.security.KeyStore;
import java.security.MessageDigest;
import java.security.PrivateKey;
import java.security.SecureRandom;
import java.security.Signature;
import java.security.cert.X509Certificate;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Comparator;
import java.util.HexFormat;
import java.util.List;
import java.util.regex.Pattern;
import java.util.zip.ZipEntry;
import java.util.zip.ZipFile;

public class ReleaseSigning {
    static final String PACKAGE = "com.kemloop.app";
    static final String REPOSITORY = "https://github.com/kemloop/kemloop";

    /** Signs update.json: what installed apps check before they install anything. */
    static final String UPDATE = "update";
    /** Signs the APK for Android 13 or later. */
    static final String ANDROID = "android";
    /** The key of the first test versions: signs the APK for earlier Androids, and update.json for app 0.9 and earlier. */
    static final String FIRST = "first";

    /** Android 13. Google advises against changing the key on earlier ones. */
    static final int ROTATION_SDK = 33;

    /** "KLVK", version 1, suite 0x0101 (spec/01): goes before the raw ML-DSA-65 key. */
    static final byte[] KEY_PREFIX = {'K', 'L', 'V', 'K', 1, 1, 1};
    static final int RAW_KEY = 1952;

    static final Pattern VERSION = Pattern.compile("\\d{1,6}\\.\\d{1,6}\\.\\d{1,6}");

    /** A mistake to explain without a stack trace. */
    static class Stop extends Exception {
        Stop(String message) {
            super(message);
        }
    }

    public static void main(String[] args) {
        try {
            Path folder = keyFolder();
            switch (args.length == 0 ? "" : args[0]) {
                case "create-keys" -> createKeys(folder);
                case "sign" -> sign(folder, args.length > 1 ? Path.of(args[1]) : newestBuild());
                default -> throw new Stop("Use: create-keys, or sign [kemloop-VERSION-to-sign.zip]");
            }
        } catch (Stop e) {
            System.err.println("\nSTOPPED: " + e.getMessage());
            System.exit(1);
        } catch (Exception e) {
            e.printStackTrace();
            System.exit(1);
        }
    }

    static Path keyFolder() {
        String chosen = System.getenv("KEMLOOP_KEYS");
        return chosen != null ? Path.of(chosen) : Path.of(System.getProperty("user.home"), "Kemloop release keys");
    }

    // ---- Keys

    static void createKeys(Path folder) throws Exception {
        Path store = folder.resolve("kemloop-release.p12");
        if (Files.exists(store)) throw new Stop("There are keys already in " + folder + ". They are never replaced.");

        say("""
            This makes the keys that sign Kemloop's releases. They stay on this computer
            and on the copy you choose. Never send them to anyone or put them on GitHub.
            """);
        Path oldStore = path(ask("Current test key (drag the .p12 file here and press Enter): "));
        if (!Files.isRegularFile(oldStore)) throw new Stop("There is no file at " + oldStore);
        KeyStore.PrivateKeyEntry first = onlyKey(oldStore, secret("Its password: "));
        Path backup = path(ask("Folder for the copy, on a USB drive (drag it here and press Enter): "));
        if (!Files.isDirectory(backup)) throw new Stop("There is no folder at " + backup);
        Path copy = backup.resolve("kemloop-release.p12");
        if (Files.exists(copy)) throw new Stop("There are keys already in " + backup + ". They are never replaced.");

        String password = newPassword();
        say("\nThe password of the new keys. Write it on paper, and keep it away from the USB drive:\n\n    "
            + password + "\n\nWithout it the keys are useless, and nobody can recover it.\n");
        while (!secret("Type it, to check what you wrote: ").strip().equalsIgnoreCase(password)) {
            say("It is not the same. Look at it again.");
        }

        // Only a finished file gets the final name.
        Files.createDirectories(folder);
        Path draft = folder.resolve("unfinished.p12");
        Files.deleteIfExists(draft);
        say("Making the keys...");
        keytool(draft, password, UPDATE, "-keyalg", "ML-DSA-65");
        keytool(draft, password, ANDROID, "-keyalg", "RSA", "-keysize", "4096");
        KeyStore keys = open(draft, password);
        keys.setEntry(FIRST, first, new KeyStore.PasswordProtection(password.toCharArray()));
        try (var out = Files.newOutputStream(draft)) {
            keys.store(out, password.toCharArray());
        }
        Files.copy(draft, copy);
        // The copy is opened, not just written.
        Keys made = new Keys(open(copy, password), password);
        Files.move(draft, store);

        Path publicKey = folder.resolve("update.klvk");
        Files.write(publicKey, made.publicKey());
        Files.writeString(folder.resolve("android-certificate.txt"), fingerprint(made.cert(ANDROID)) + "\n");
        say("\nDone. The keys are in " + store + "\nand the copy in " + copy
            + "\n\nThese two are public and go in the repository:"
            + "\n  " + publicKey + " (SHA-256 " + sha256(made.publicKey()) + ")"
            + "\n  android-certificate.txt: " + fingerprint(made.cert(ANDROID)));
    }

    /** More than 120 random bits, without letters and digits that look alike. */
    static String newPassword() {
        String letters = "abcdefghjkmnpqrstuvwxyz23456789";
        SecureRandom random = new SecureRandom();
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < 25; i++) {
            if (i > 0 && i % 5 == 0) out.append('-');
            out.append(letters.charAt(random.nextInt(letters.length())));
        }
        return out.toString();
    }

    static void keytool(Path store, String password, String alias, String... algorithm) throws Exception {
        List<String> command = new ArrayList<>(List.of(
            Path.of(System.getProperty("java.home"), "bin", "keytool").toString(),
            "-genkeypair", "-keystore", store.toString(), "-storetype", "PKCS12", "-storepass:env", "KEMLOOP_PASSWORD",
            "-alias", alias, "-validity", "20000", "-dname", "CN=Kemloop " + alias));
        command.addAll(List.of(algorithm));
        ProcessBuilder builder = new ProcessBuilder(command).inheritIO();
        builder.environment().put("KEMLOOP_PASSWORD", password);
        if (builder.start().waitFor() != 0) throw new Stop("keytool could not make the key. Java 25 or later is needed.");
    }

    static KeyStore open(Path file, String password) throws Exception {
        KeyStore store = KeyStore.getInstance("PKCS12");
        try (InputStream in = Files.newInputStream(file)) {
            store.load(in, password.toCharArray());
        } catch (IOException e) {
            throw new Stop("The password does not open " + file);
        }
        return store;
    }

    static KeyStore.PrivateKeyEntry onlyKey(Path file, String password) throws Exception {
        KeyStore store = open(file, password);
        List<String> names = java.util.Collections.list(store.aliases());
        if (names.size() != 1) throw new Stop(file + " has " + names.size() + " keys instead of one.");
        return (KeyStore.PrivateKeyEntry)
            store.getEntry(names.get(0), new KeyStore.PasswordProtection(password.toCharArray()));
    }

    record Keys(KeyStore store, String password) {
        PrivateKey key(String name) throws Exception {
            return (PrivateKey) store.getKey(name, password.toCharArray());
        }

        X509Certificate cert(String name) throws Exception {
            return (X509Certificate) store.getCertificate(name);
        }

        /** The public half of the update key, as the app carries it. */
        byte[] publicKey() throws Exception {
            byte[] spki = cert(UPDATE).getPublicKey().getEncoded();
            byte[] out = Arrays.copyOf(KEY_PREFIX, KEY_PREFIX.length + RAW_KEY);
            System.arraycopy(spki, spki.length - RAW_KEY, out, KEY_PREFIX.length, RAW_KEY);
            return out;
        }
    }

    // ---- Releases

    /** The newest build in the downloads folder. */
    static Path newestBuild() throws Exception {
        Path downloads = Path.of(System.getProperty("user.home"), "Downloads");
        try (var files = Files.list(downloads)) {
            return files
                .filter(f -> f.getFileName().toString().matches("kemloop-[0-9.]+-to-sign.*\\.zip"))
                .max(Comparator.comparingLong(f -> f.toFile().lastModified()))
                .orElseThrow(() -> new Stop("There is no kemloop-VERSION-to-sign.zip in " + downloads));
        }
    }

    static void sign(Path folder, Path build) throws Exception {
        Path store = folder.resolve("kemloop-release.p12");
        if (!Files.exists(store)) throw new Stop("There are no keys in " + folder + ". Make them with create-keys.cmd.");

        String version;
        String commit;
        Path work = Files.createTempDirectory("kemloop-sign");
        Path unsigned = work.resolve("unsigned.apk");
        Path installer = work.resolve("installer.exe");
        try (ZipFile zip = new ZipFile(build.toFile())) {
            version = text(zip, "version.txt");
            commit = text(zip, "commit.txt");
            if (!VERSION.matcher(version).matches() || !commit.matches("[0-9a-f]{40}")) {
                throw new Stop(build + " is not a build of the app-release workflow.");
            }
            extract(zip, "app-release.apk", unsigned);
            extract(zip, "kemloop-" + version + "-windows.exe", installer);
        }

        say("Build:    " + build
            + "\nVersion:  " + version
            + "\nCommit:   " + REPOSITORY + "/commit/" + commit
            + "\n\nSign it only if you started this build yourself and that is the commit you expect."
            + "\nEvery installed app will trust what you sign.\n");
        if (!ask("Type the version to go on: ").strip().equals(version)) throw new Stop("Nothing was signed.");
        String password = secret("Password of the keys: ").strip().toLowerCase();
        Keys keys = new Keys(open(store, password), password);
        checkApk(unsigned, keys);

        Path out = build.toAbsolutePath().resolveSibling("kemloop-" + version + "-signed");
        Files.createDirectories(out);
        Path apk = out.resolve("kemloop-" + version + ".apk");
        Path exe = out.resolve("kemloop-" + version + "-windows.exe");
        signApk(unsigned, apk, keys);
        Files.copy(installer, exe, StandardCopyOption.REPLACE_EXISTING);

        // The same bytes that app 0.5.0 and later read (ADR 0013).
        byte[] manifest = ("{\n  \"type\": \"kemloop-app-update\",\n  \"version\": \"" + version + "\",\n  \"files\": [\n"
            + entry("android", apk) + ",\n" + entry("windows", exe) + "\n  ]\n}\n").getBytes(StandardCharsets.UTF_8);
        Files.write(out.resolve("update.json"), manifest);
        Files.write(out.resolve("update.json.mldsa65"), signature("ML-DSA-65", keys, UPDATE, manifest));
        Files.write(out.resolve("update.json.sig"), signature("SHA256withRSA", keys, FIRST, manifest));

        String notes = "Test version of the Kemloop app. Not audited: do not use it for anything important yet.\n\n"
            + "SHA-256 (Windows 10 or later): " + sha256(exe) + "\n\n"
            + "SHA-256 (Android 8.0 or later): " + sha256(apk) + "\n\n"
            + "Android certificate SHA-256 (Android 13 or later): " + fingerprint(keys.cert(ANDROID)) + "\n\n"
            + "Android certificate SHA-256 (earlier versions): " + fingerprint(keys.cert(FIRST)) + "\n";
        String page = REPOSITORY + "/releases/new?prerelease=1&tag=app-v" + version + "&target=" + commit
            + "&title=" + encode("Kemloop " + version + " (test)") + "&body=" + encode(notes);
        say("\nSigned. Now, on the page that opens:"
            + "\n  1. Drag there the 5 files of " + out
            + "\n  2. Wait until they finish uploading, and press \"Publish release\".\n\n" + page);
        show(out, page);
    }

    /** Stops what would break the installed apps, or is not the app. */
    static void checkApk(Path apk, Keys keys) throws Exception {
        try (ZipFile zip = new ZipFile(apk.toFile())) {
            ByteBuffer manifest = ByteBuffer.wrap(read(zip, "AndroidManifest.xml"));
            String name = ApkUtils.getPackageNameFromBinaryAndroidManifest(manifest.duplicate());
            if (!name.equals(PACKAGE)) throw new Stop("The APK is of another app: " + name);
            if (ApkUtils.getDebuggableFromBinaryAndroidManifest(manifest.duplicate())) {
                throw new Stop("The APK is a debug build.");
            }
            // An app with another key would never accept another update from this project.
            byte[] key = keys.publicKey();
            List<String> libraries = zip.stream().map(ZipEntry::getName)
                .filter(n -> n.matches("lib/[^/]+/libkemloop_bridge\\.so")).toList();
            if (libraries.isEmpty()) throw new Stop("The APK has no Kemloop library.");
            for (String library : libraries) {
                if (!contains(read(zip, library), key)) {
                    throw new Stop("The app in this build does not carry your update key (" + library + "). Do not publish it.");
                }
            }
        }
    }

    static void signApk(Path in, Path out, Keys keys) throws Exception {
        var first = new ApkSigner.SignerConfig.Builder(FIRST, keys.key(FIRST), List.of(keys.cert(FIRST))).build();
        var android = new ApkSigner.SignerConfig.Builder(ANDROID, keys.key(ANDROID), List.of(keys.cert(ANDROID))).build();
        // The first key says that it hands over to the new one, so nobody has to
        // install the app again. By default it cannot take the app back.
        var lineage = new SigningCertificateLineage.Builder(
            new SigningCertificateLineage.SignerConfig.Builder(keys.key(FIRST), keys.cert(FIRST)).build(),
            new SigningCertificateLineage.SignerConfig.Builder(keys.key(ANDROID), keys.cert(ANDROID)).build()).build();
        new ApkSigner.Builder(List.of(first, android))
            .setInputApk(in.toFile())
            .setOutputApk(out.toFile())
            .setV1SigningEnabled(false)
            .setV2SigningEnabled(true)
            .setV3SigningEnabled(true)
            .setSigningCertificateLineage(lineage)
            .setMinSdkVersionForRotation(ROTATION_SDK)
            .build()
            .sign();
        checkSigner(out, 26, ROTATION_SDK - 1, keys.cert(FIRST));
        checkSigner(out, ROTATION_SDK, Integer.MAX_VALUE, keys.cert(ANDROID));
    }

    static void checkSigner(Path apk, int from, int to, X509Certificate expected) throws Exception {
        var result = new ApkVerifier.Builder(apk.toFile())
            .setMinCheckedPlatformVersion(from).setMaxCheckedPlatformVersion(to).build().verify();
        if (!result.isVerified() || !result.getSignerCertificates().equals(List.of(expected))) {
            throw new Stop("The signed APK is not valid from Android API " + from + ": " + result.getAllErrors());
        }
    }

    static byte[] signature(String algorithm, Keys keys, String name, byte[] message) throws Exception {
        Signature signer = Signature.getInstance(algorithm);
        signer.initSign(keys.key(name));
        signer.update(message);
        byte[] signature = signer.sign();
        signer.initVerify(keys.cert(name).getPublicKey());
        signer.update(message);
        if (!signer.verify(signature)) throw new Stop("The signature of " + name + " is not valid.");
        return signature;
    }

    static String entry(String system, Path file) throws Exception {
        return "    { \"system\": \"" + system + "\", \"name\": \"" + file.getFileName() + "\", \"size\": "
            + Files.size(file) + ", \"sha256\": \"" + sha256(file) + "\" }";
    }

    // ---- Files

    static byte[] read(ZipFile zip, String name) throws Exception {
        ZipEntry entry = zip.getEntry(name);
        if (entry == null) throw new Stop(zip.getName() + " has no " + name);
        try (InputStream in = zip.getInputStream(entry)) {
            return in.readAllBytes();
        }
    }

    static String text(ZipFile zip, String name) throws Exception {
        return new String(read(zip, name), StandardCharsets.UTF_8).strip();
    }

    static void extract(ZipFile zip, String name, Path to) throws Exception {
        Files.write(to, read(zip, name));
        to.toFile().deleteOnExit();
    }

    static boolean contains(byte[] all, byte[] part) {
        for (int i = 0; i <= all.length - part.length; i++) {
            if (all[i] == part[0] && Arrays.equals(all, i, i + part.length, part, 0, part.length)) return true;
        }
        return false;
    }

    static String sha256(byte[] bytes) throws Exception {
        return HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(bytes));
    }

    static String sha256(Path file) throws Exception {
        return sha256(Files.readAllBytes(file));
    }

    static String fingerprint(X509Certificate cert) throws Exception {
        return sha256(cert.getEncoded());
    }

    // ---- The person

    static void say(String text) {
        System.out.println(text);
    }

    static final BufferedReader INPUT = new BufferedReader(new InputStreamReader(System.in));

    static String ask(String question) throws Exception {
        System.out.print(question);
        System.out.flush();
        String line = INPUT.readLine();
        if (line == null) throw new Stop("No answer.");
        return line;
    }

    /** Not shown while it is typed, except when a test answers. */
    static String secret(String question) throws Exception {
        var console = System.console();
        if (console == null || !console.isTerminal()) return ask(question);
        char[] typed = console.readPassword("%s", question);
        if (typed == null) throw new Stop("No answer.");
        return new String(typed);
    }

    /** Windows puts quotes around a dragged file with spaces in its name. */
    static Path path(String typed) {
        return Path.of(typed.strip().replaceAll("^\"|\"$", ""));
    }

    static String encode(String text) {
        return URLEncoder.encode(text, StandardCharsets.UTF_8);
    }

    static void show(Path folder, String page) {
        if (System.getenv("CI") != null || !Desktop.isDesktopSupported()) return;
        try {
            Desktop.getDesktop().open(folder.toFile());
            Desktop.getDesktop().browse(URI.create(page));
        } catch (IOException | UnsupportedOperationException e) {
            say("Open the page and the folder above by hand.");
        }
    }
}
