"""Regenerate the bundled English cue classifier with scikit-learn 1.10.0.

Only these synthetic cue spellings are training data. No player audio or messages.
The client counts the same binary character features and reads fixed point weights.
"""
import json
from pathlib import Path

from sklearn.feature_extraction.text import CountVectorizer
from sklearn.linear_model import LogisticRegression


SAMPLES = {
    "command": "command commands comande comman comandd commmand kummand cammand",
    "slash": "slash forwardslash forwardslach forewardslash fowardslash forwardslosh forwardslas",
    "emote": "emote emotes emoat emoot emout emott emmot emot emmoat eemote",
    "translate": "autotranslate autotranslation autotranslat ototranslate autotranslatee autotransleit",
    "party": "party partiee partty pardy parti partee paarty partee",
    "linkshell": "linkshell linkshelle linkshells linkshel lynkshell lynkshel linkshall linkshawl linksheal linkcell",
    "plain": """
        part plan participate partial parts partner partly parties parting partygoers hearty pretty parking
        parrot pardon parity patty particular parted passion patty please pass ready play hello meet lets
        link links linked linking linkshould linkshare linkthe linkis shell shelly shellfish like liked
        translate translation auto automatic automobile author forward forwards fall follow slashers slow flash
        mode mote note emotion remote emoji emoticon emotionless move more email enjoy everyone
        say saying says sayings stay save sent said same speaking see team zone help cast bow wave
        come comeand common commander commanders commanded commanding comment commute and can camping
    """,
}


def train():
    rows = [(f"^{cue}$", label) for label, cues in SAMPLES.items() for cue in sorted(set(cues.split()))]
    texts, labels = zip(*rows)
    features = CountVectorizer(analyzer="char", ngram_range=(2, 3), binary=True)
    model = LogisticRegression(C=25, class_weight="balanced", max_iter=500, tol=1e-8)
    model.fit(features.fit_transform(texts), labels)
    # Thousandths keep the file small and permit deterministic integer accumulation.
    weights = (model.coef_.T * 1000).round().astype(int)
    return {
        "labels": list(model.classes_),
        "bias": (model.intercept_ * 1000).round().astype(int).tolist(),
        "weights": {k: v.tolist() for k, v in zip(features.get_feature_names_out(), weights)},
    }


if __name__ == "__main__":
    dest = Path(__file__).resolve().parents[1] / "crates/vana-client/src/client/dictation/cues.json"
    dest.parent.mkdir(exist_ok=True)
    dest.write_text(json.dumps(train(), separators=(",", ":")) + "\n", encoding="utf-8", newline="\n")
