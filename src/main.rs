type TermInCorpusCount = u64;

struct Document {
    id: String,
    text: String
}

// { "id_1" : "Alice has a cat", "id_2" : "Cats are great", "id_3" : "Dogs are great too", "id_4" : "I want to buy a cat"  } 

impl Document {
    fn new(id: &str, text: &str) -> Self {
        Self {
                id: String::from(id),
                text: String::from(text)
            }
    }
}


struct Corpus<'doc_ref> {
    documents: Vec<&'doc_ref Document>
}

impl<'doc_ref> Corpus<'doc_ref> {

    fn new(documents: Vec<&'doc_ref Document>) -> Self {

        Self { documents }
    }

    fn get_corpus_size(&self) -> usize {
        self.documents.len()
    }

    fn get_document_by_id(&self, id: &str) -> &Document {

        self.documents.iter().find(|doc| &*doc.id == id).unwrap()

    } 

    fn tf(&self, term: &str, document_id: &str) -> f64 {
        let documents_tokens = self.get_document_by_id(document_id).text.split_whitespace().collect::<Vec<_>>();

        if documents_tokens.len() == 0 {
            0.0
        }
        else {
            let total_terms_in_documents = documents_tokens.len() as f64;
            let mut term_count: f64 = 0.0;
            for word in documents_tokens {
                if word == term {
                    term_count += 1.0
                }
            }

            term_count / total_terms_in_documents
        }
    }


    fn calculate_term_count_in_documents(&self, term: &str) -> TermInCorpusCount {

            let term = String::from(term);
            self.documents
                .iter()
                .map(
                    |document| document.text
                        .split_whitespace()
                        .any(|x| x == term)
                )
                .map(|x| x as u64)
                .sum::<TermInCorpusCount>()
    }

    fn idf(&self, term: &str) -> f64{
        
        let term_count_in_documents= self.calculate_term_count_in_documents(term);
        // Offset if no occurence in documents
        if term_count_in_documents == 0 {
            (1.0 + self.get_corpus_size() as f64).log10()
        }
        // Proper idf otherwise
        else {
            (self.get_corpus_size() as f64 / term_count_in_documents as f64).log10()
        }
    }


    fn tfidf(&self, term: &str, document_id: &str) -> f64{
        self.tf(term, document_id) * self.idf(term)
    }

}

//TODO
// Implement corpus loading
// Implement tf
// Implement idf
// Implement tfidf
// ??
// Profit
// tf("cat", ["Cat", "is", "in", "the", "bag"])
// load documents
// create corpus

// Struktura(sciezki_do_plikow|lokalne Stringi, stop_words)
// Struktura.tfidf("kot", dokument)
// Struktura.idf("kot")
// Struktura.tf("kot", dokument)

// Struktura.tf_wszystkich_wyrazow_dokumentu --> tabela
// Struktura.idf_wszystkich_wyrazow_dokumentu --> tabela
// Struktura.tfidf_wszystkich_wyrazow_dokumentu --> tabela

fn main() {

    let document_one = Document::new("id_1", "Jakub jest miły");
    let document_two = Document::new("id_2", "Nie ma tu imienia");
    let document_three = Document::new("id_3", "Jakub Doe");

    let corpus = Corpus::new(vec![&document_one, &document_two, &document_three]);
    let corpus_count = corpus.get_corpus_size();
    let term = "Jakub";

    let tf = corpus.tf(term, "id_3");
    let idf = corpus.idf(term);
    let tfidf = corpus.tfidf(term, "id_3");

    println!("Corpus length: {corpus_count}");
    println!("TF for {term} in document id_3: {tf}");
    println!("IDF for {term}: {idf}");
    println!("TFIDF for {term} in document id_3: {tfidf}");

}

// #[cfg(test)]
// mod tests {
//     // Note this useful idiom: importing names from outer (for mod tests) scope.
//     use super::*;

//     #[test]
//     fn test_tf() {
        
//         assert_eq!(tf("cat", "Cat is in the bag"), 0.0); 
//         assert_eq!(tf("cat", "cat is in the bag"), 1.0 / 5.0);
//     }


//     #[test]
//     fn test_idf() {

//         // (corpus_count / term_occurence_in_documents as f64).log10()
//         // (5 / 5.0).log10()

//         let test_corpus = vec![
//             "cat cat is nice",
//             "something's got to give",
//             "dogs like a cat",
//             "our cat is called Jimmy",
//             "not really but a cat can be nice"
//         ];
        
//         assert_eq!(idf("cat", &test_corpus), (5.0 / 4.0 as f64).log10()); 
//         assert_eq!(idf("dogs", &test_corpus), (5.0 / 1.0 as f64).log10());
//         assert_eq!(idf("not in corpus", &test_corpus), (1.0 + 5.0 / 1.0 + 0.0 as f64).log10());
//     }


//     #[test]
//     fn test_tfidf() {

//         let test_corpus = vec![
//             "cat cat cat cat cat",
//             "nothis is true everything is permitted",
//             "it's not about a cat it's about us!",
//             "I think I'd like to buy a pet one day",
//             "cat or a dog?",
//         ];
        
//         assert_eq!(tfidf("cat", test_corpus[0], &test_corpus), 0.0); 
//         assert_eq!(tfidf("cat", test_corpus[1], &test_corpus), 1.0 / 5.0);
//         // assert_eq!(tf("cat", "".to_string()), Err("asdasd"))
//     }
// }