#include "llama-grammar.h"
#include <fstream>
#include <iostream>
#include <string>
#include <algorithm>
int main(int argc, char **argv) {
    if(argc!=2) return 2;
    std::ifstream in(argv[1], std::ios::binary);
    std::string grammar((std::istreambuf_iterator<char>(in)),{});
    llama_grammar_parser parser;
    if(!parser.parse(grammar.c_str()) || !parser.symbol_ids.count("root")) return 3;
    auto rules=parser.c_rules();
    auto accept=[&](const std::string &text){
        auto *g=llama_grammar_init_impl(nullptr,rules.data(),rules.size(),parser.symbol_ids.at("root"));
        if(!g) return false;
        for(unsigned char c:text) {
            llama_grammar_accept(g,c);
            if(llama_grammar_get_stacks(g).empty()) break;
        }
        const auto &stacks=llama_grammar_get_stacks(g);
        bool ok=std::any_of(stacks.begin(),stacks.end(),[](const auto &s){return s.empty();});
        llama_grammar_free_impl(g);
        return ok;
    };
    const std::string field=R"({"name":"title","kind":"string","nullable":false,"max_length":80})";
    const std::string prefix=R"({"model":"Note","table":"notes","slug":"notes","web_ui":true,"fields":[)";
    const std::string spec=prefix+field+"]}";
    std::string many=prefix+field; for(int i=0;i<15;i++) many+=","+field;
    auto too_many=many+","+field+"]}";
    many+="]}";
    if(!accept(spec)||!accept("{\"unsupported\":true}")||!accept(many)||
       accept("[]")||accept(spec.substr(0,spec.size()-1))||accept(spec+"x")||accept(too_many)||
       accept(R"({"unsupported":false})")||accept(prefix+R"({"name":"x","kind":"float","nullable":false,"max_length":null}]})")||
       accept(prefix+R"({"name":"x","kind":"string","nullable":false,"max_length":80,"code":"bad"}]})")) return 4;
    std::cout<<"Native grammar parser: three positive and seven negative syntax controls passed; no model.\n";
}
