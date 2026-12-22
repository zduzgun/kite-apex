# KITE 0.3.5-rc.1 kaynak ağacı

CPU araştırma sürümü Hop, Cruise, Soar ve Apex’i ortak üç CNN ile çalıştırır. Kullanım ve testler için [sürüm belgesine](../README.md), ağırlıkların kaynağı için [model manifestine](assets/gnina-1.3.3/provenance.json) bakın.

`cargo build --offline --locked --release --features embedded-cnn` ürün ikilisini derler. `benchmark-controls` özelliği yalnız eşit bütçe deneyindeki motor ve tohum seçimlerine ayrılmıştır. [Ürün derleme betikleri](../build/) · [Dış panel protokolü](../benchmark/PROTOCOL.md)

