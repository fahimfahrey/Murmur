import SwiftUI
import AVFoundation

private func recognize(_ pcm: [Int16], bengali: Bool) throws -> String {
    guard let model = Bundle.main.url(forResource: bengali ? "bn" : "en-ru-uk", withExtension: "tzf"),
          let voice = Bundle.main.url(forResource: "silero_vad", withExtension: "onnx") else { throw CocoaError(.fileNoSuchFile) }
    let a = try Data(contentsOf: model, options: .mappedIfSafe)
    let v = try Data(contentsOf: voice, options: .mappedIfSafe)
    guard !pcm.isEmpty else {return ""}
    var result = [UInt8](repeating: 0, count: 65536)
    let n: Int32 = a.withUnsafeBytes { (asr: UnsafeRawBufferPointer) in
        v.withUnsafeBytes { (vad: UnsafeRawBufferPointer) in
            murmur_decode(asr.bindMemory(to: UInt8.self).baseAddress, asr.count,
                         vad.bindMemory(to: UInt8.self).baseAddress, vad.count,
                         pcm, pcm.count, bengali ? 1 : 0, &result, 65536)
        }
    }
    guard n >= 0 else { throw CocoaError(.fileReadCorruptFile) }
    return String(decoding: result.prefix(Int(n)), as: UTF8.self)
}

// Copy mono samples into a bounded memory buffer. Resample off the audio thread.
private final class Capture: @unchecked Sendable {
    private let lock = NSLock()
    private let format: AVAudioFormat
    private var samples = [Float]()
    init(_ f: AVAudioFormat) throws {
        guard f.sampleRate >= 8000, f.sampleRate <= 192000, f.channelCount > 0,
              f.commonFormat == .pcmFormatFloat32, !f.isInterleaved,
              let mono = AVAudioFormat(standardFormatWithSampleRate: f.sampleRate, channels: 1)
        else {throw CocoaError(.fileReadCorruptFile)}
        format = mono
        samples.reserveCapacity(Int(f.sampleRate)*60)
    }
    func receive(_ b: AVAudioPCMBuffer) {
        guard let data = b.floatChannelData?[0] else {return}
        lock.lock()
        defer {lock.unlock()}
        let count = min(Int(b.frameLength), Int(format.sampleRate)*60 - samples.count)
        if count > 0 {samples.append(contentsOf: UnsafeBufferPointer(start: data, count: count))}
    }
    func finish() throws -> [Int16] {
        lock.lock()
        defer {lock.unlock()}
        guard !samples.isEmpty else {return []}
        guard let dst = AVAudioFormat(commonFormat: .pcmFormatInt16, sampleRate: 16000, channels: 1, interleaved: false),
              let converter = AVAudioConverter(from: format, to: dst),
              let input = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: AVAudioFrameCount(samples.count)),
              let output = AVAudioPCMBuffer(pcmFormat: dst, frameCapacity: 960256),
              let data = input.floatChannelData?[0] else {throw CocoaError(.fileReadCorruptFile)}
        input.frameLength = input.frameCapacity
        samples.withUnsafeBufferPointer {data.update(from: $0.baseAddress!, count: $0.count)}
        var supplied = false
        var error: NSError?
        let status = converter.convert(to: output, error: &error) { _, state in
            if supplied {state.pointee = .endOfStream; return nil}
            supplied = true
            state.pointee = .haveData
            return input
        }
        guard status != .error, error == nil, let pcm = output.int16ChannelData?[0]
        else {throw CocoaError(.fileReadCorruptFile)}
        return Array(UnsafeBufferPointer(start: pcm, count: min(Int(output.frameLength),960000)))
    }
}

@MainActor final class Recorder: ObservableObject {
    @Published var text = ""
    @Published var status = "Record here, then send a transcript to the Murmur keyboard."
    @Published var bengali = true
    @Published var recording = false
    @Published var busy = false
    private var audio: AVAudioEngine?
    private var capture: Capture?
    private var timer: Timer?
    func start() async {
        guard !busy && !recording else { return }
        busy = true
        defer { busy = false }
        guard await AVAudioApplication.requestRecordPermission() else {status = "Allow microphone access in Settings."; return}
        guard UIApplication.shared.applicationState == .active else {return}
        do {
            let session = AVAudioSession.sharedInstance()
            try session.setCategory(.record, mode: .measurement)
            try session.setActive(true)
            let r = AVAudioEngine()
            let input = r.inputNode
            let format = input.outputFormat(forBus: 0)
            let sink = try Capture(format)
            input.installTap(onBus: 0, bufferSize: 1024, format: format) { buffer, _ in sink.receive(buffer) }
            do {try r.start()} catch {input.removeTap(onBus: 0); throw error}
            capture = sink
            audio = r
            recording = true
            text = ""
            Handoff.clear()
            status = "Listening · 60 second limit"
            timer = Timer.scheduledTimer(withTimeInterval: 60, repeats: false) { [weak self] _ in
                Task { @MainActor in self?.stop() }
            }
        } catch {
            try? sessionOff()
            status = "Could not start recording."
        }
    }
    private func sessionOff() throws {
        try AVAudioSession.sharedInstance().setActive(false, options: .notifyOthersOnDeactivation)
    }
    func stop() {
        guard recording else {return}
        timer?.invalidate()
        audio?.stop()
        audio?.inputNode.removeTap(onBus: 0)
        audio = nil
        try? sessionOff()
        recording = false
        busy = true
        status = "Transcribing…"
        let sink = capture, language = bengali
        capture = nil
        Task {
            defer {busy = false}
            do {
                text = try await Task.detached {
                    return try recognize(sink?.finish() ?? [], bengali: language)
                }.value
                status = text.isEmpty ? "No words detected." : "Review your text before sending."
            } catch {status = "Transcription failed. Try again."}
        }
    }
}
@main struct Murmur: App {
    @StateObject var recorder = Recorder()
    @Environment(\.scenePhase) var phase
    var body: some Scene {
        WindowGroup {
            NavigationStack {
                Form {
                    Picker("Language", selection: $recorder.bengali) {
                        Text("Bengali").tag(true)
                        Text("English").tag(false)
                    }.disabled(recorder.busy || recorder.recording)
                    Button(recorder.recording ? "Stop" : "Record") {
                        if recorder.recording {recorder.stop()} else {Task {await recorder.start()}}
                    }.disabled(recorder.busy)
                    Text(recorder.status)
                    TextEditor(text: $recorder.text).font(.custom("NotoSerifBengali-Regular",size:19)).frame(minHeight:140)
                    Button("Send to keyboard") {
                        do {
                            try Handoff.prepare(recorder.text)
                            recorder.status = "In your other app, select Murmur and tap Insert within 5 minutes."
                        } catch { recorder.status = "Check keyboard and App Group settings." }
                    }.disabled(recorder.text.isEmpty || recorder.busy || recorder.recording)
                    Button("Clear") {Handoff.clear(); recorder.text = ""}.disabled(recorder.busy)
                    Text("Enable Murmur in Settings → General → Keyboard → Keyboards. Allow Full Access to share text with this keyboard. No network service is used.")
                }.navigationTitle("Murmur")
            }.onChange(of: phase) { _, p in if p != .active {recorder.stop()} }
        }
    }
}

