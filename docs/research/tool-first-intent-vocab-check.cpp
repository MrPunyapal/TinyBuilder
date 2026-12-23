#include "llama.h"
#include <fstream>
#include <iostream>
#include <iterator>
#include <vector>
#include <string>
int main(int argc,char**argv){
 if(argc!=3) return 2;
 llama_log_set([](ggml_log_level,const char*,void*){},nullptr);
 auto p=llama_model_default_params();p.vocab_only=true;p.n_gpu_layers=0;
 auto *m=llama_model_load_from_file(argv[1],p);if(!m)return 3;
 std::ifstream f(argv[2],std::ios::binary);std::string text((std::istreambuf_iterator<char>(f)),{});
 if(text.empty()||text.size()>16384){llama_model_free(m);return 4;}
 std::vector<llama_token> v(4096);
 int n=llama_tokenize(llama_model_get_vocab(m),text.data(),static_cast<int>(text.size()),v.data(),static_cast<int>(v.size()),true,true);
 if(n<1||n>4096){llama_model_free(m);return 5;}
 std::cout<<"["; for(int i=0;i<n;i++){if(i)std::cout<<",";std::cout<<v[i];}std::cout<<"]\n";
 llama_model_free(m);return 0;
}
