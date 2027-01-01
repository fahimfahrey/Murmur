import UIKit
final class Input: UIInputViewController {
    private let insert = UIButton(type: .system)
    override func viewDidLoad() {
        super.viewDidLoad()
        let globe = UIButton(type: .system)
        globe.setTitle("Next keyboard", for: .normal)
        globe.addTarget(self, action: #selector(handleInputModeList(from:with:)), for: .allTouchEvents)
        insert.setTitle("Insert transcript", for: .normal)
        insert.addTarget(self, action: #selector(send), for: .touchUpInside)
        let stack = UIStackView(arrangedSubviews: [insert,globe])
        stack.axis = .vertical
        stack.distribution = .fillEqually
        stack.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(stack)
        NSLayoutConstraint.activate([stack.topAnchor.constraint(equalTo: view.topAnchor),
            stack.bottomAnchor.constraint(equalTo: view.bottomAnchor),stack.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            stack.trailingAnchor.constraint(equalTo: view.trailingAnchor),stack.heightAnchor.constraint(greaterThanOrEqualToConstant: 116)])
    }
    override func viewWillAppear(_ animated: Bool) {
        super.viewWillAppear(animated)
        insert.setTitle("Insert transcript",for:.normal)
    }
    @objc private func send() {
        guard hasFullAccess else {insert.setTitle("Enable Full Access for Murmur",for:.normal);return}
        guard textDocumentProxy.isSecureTextEntry != true else {return}
        guard let text = Handoff.take() else {insert.setTitle("Send a new transcript in Murmur",for:.normal);return}
        textDocumentProxy.insertText(text)
        insert.setTitle("Inserted", for:.normal)
    }
}
