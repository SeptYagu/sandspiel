// Reversible inner-bank pocket with paired real seed and no-seed observations.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync,writeFileSync } from "node:fs";
import { plan,ids } from "./inner-pocket-plan.mjs";
import { lane,parked } from "./lane-observe.mjs";
import { traceGrass } from "./renewal-trace.mjs";
import { retainedBalance } from "./parity-split.mjs";
const pins={"300/11/0":[[["f9584e9bf23470d5214856f082ddb104760661a88ca4d3ad834c0d4f98b9fc06",9024,93,234,false],["40c7e0d650b816b052171c74d1f2b4e4f52e70d994f5a3264fc760b1d22a4b13",9024,93,234,false]],[["b0eb8158379716415fa40163c785836647c2a93a562795556d2155d15ae96a3f",null,0,218,false],["54e649eec6f97824d49cdd107313a6e5e58ceeec8e8e11b8ccadad12d0998a74",null,0,222,true]]],"300/11/1":[[["f1953db0637f7e66d31bf64deba6dcd04fec052404bbd117eab390aaee864dd9",null,0,236,false],["acac1393ccad8bab34b7ba81e75c02bd267465929e3f9ba013fed7492e198f4c",null,0,236,false]],[["b7f1833b97dd4dccb6f2f3fe1d0c36debd8dcfe4320b96e32a92081efaef5870",null,0,243,false],["a91c34f3413dd2620fed20d15c2f1aa21cf126028e8dd8ac78cea2193ecf1fed",null,0,241,true]]],"300/5/0":[[["d9e3591be5cb8d917d9335905a67fd662d3f7844450c347c6936d4c96c51c032",null,0,0,false],["07a3f48a86f8f858b038bc434ae1fc07d1b638a0fddf529eb19398b69bc9579b",null,0,0,false]],[["616823fb077dd748942d8cf64940b1d1c2911a8dd530dc5a2dd0487619d6cae7",8960,99,0,false],["99d00af23655810ec739d5a4b0eafdd31a589ac65ca11e6ad8ba01f96e722654",null,0,0,true]]],"300/5/1":[[["90d11e27e2022ffff57e7c2ffe18ce6c2e135fff414d74ac560f590e19daa8d2",null,0,0,false],["2a4320a9be2f07cfb224b4ef68cd25666796b6a2940373f3c5e90b2a1b586aac",null,0,0,false]],[["87c0b7cddd573199bc7dc43a872b0e7f9015926f1fbcb1c2b0d280af3d0d1750",8768,99,0,false],["b0f1138f530e33ce62ebec7f22cdc0af51e9172fc2df9acddf74c26cd0a9e030",null,0,0,true]]],"300/2/0":[[["005aa5f9a6a0ae2de4f8728210a5f3df2e5437ebb89b02d4f819ceff32173662",null,0,153,false],["b855ad3bcc3fcea807efe5947e3bbb9b5ffd4fb878615d225d8874c521b8dd19",null,0,153,false]],[["84c5489bbd1bb0a5e273d7c9a983afcef32b31bfb8602a6fad5ff77c84f0b154",null,0,143,false],["94918f2b419c6447981e4eec7329bbcd063691a1c236afea6e86b7d46ae42b86",1408,178,145,true]]],"300/2/1":[[["247b809fb1450ee9d6f9b152f25cc4ea18f8b76a050911113cf1c3b36ca5c54d",null,0,132,false],["6a29181048eac65783069f8779ba6df563dddc146c64835a59db83146b68fe06",null,0,143,false]],[["29ed997e907d2714230e4fbe9be614913fe1265daa53d7e979035ff6b9be7c22",null,0,129,false],["88762cb65641f22d595fdf725d3216827f0859460883cdec6f6d59fab61d2931",null,0,144,true]]],"300/8/0":[[["af2bc3251cd86d0e78594b21c0cf331c0f16b4ccfe43a51fd3150c8c856b7a18",null,0,30,false],["9399cc2635be72e286500caba4591de340deafd863f8fd5569686c0f4b0177a8",8896,93,29,false]],[["9f98260f65ce5b428a4216ea2edf73fe7a82de9ee68c2760d7639ace49e837a6",null,0,33,false],["44e711c216230d10cc8302c232724ed4abd64fa15acc8baa729f53d5b5024387",null,0,31,true]]],"300/8/1":[[["19a5e1fac2c29e62200bfcedc9dd309c75f6717422e1fcee8972e8802e2d83a4",1216,187,10,false],["6c1f4a74be18bf491b741045067514557c9b9e5b1494cf5c7b89011d6db2ab37",1216,187,11,false]],[["1e9bd139e294c35ab9fcf15f4bc8f93912b0db0f76539ede81c37e587ea3963f",null,0,19,false],["df01a655d5a0ba09ced44971e4b10455d8809555c6d93fa4303512139f287e13",8768,155,13,true]]],"450/8/0":[[["830200b1869c201aa15dfc1066b4e66c1b2c57f70c34ce9159ee9aa58632cd01",null,0,63,false],["266194e07cffc793f693fa31e60ceb312c0fba1b40b32c81df43d691ce16f525",null,0,63,false]],[["a384868cd33f5e606ee611b9052ad9c35d8df1c30123a0710f4d6480ee69b586",null,0,65,false],["05101fc1718070f7c22dacbb6460b374c0fcd351d49dc8fadb49eaf738a28977",null,0,74,true]]],"450/8/1":[[["85acb26c57efaa367ed3226f7951dd11b720adc461c43450daf3d3022492b6f7",2176,163,37,false],["6890b083c5935adaa94c4182cfbfce9acc32d879d58ecc0045671871ff94d2f8",2176,136,48,false]],[["bac018de1375c744020ad37e45d6c5e1916a177506ebdeb51f5d51107bf144b2",null,0,49,false],["1cd4604c57044f0b0572257294fe6541566413fa773ddc51eb1aeda2a4f3cf60",1408,136,69,true]]],"300/14/0":[[["b9ac8f0b5250d8f72c645a24051aeae0920c24688c1e84d7b3146f5bb732fe6d",null,0,240,false],["9d537db286c4b46e52154bb30d946d69999ccd34e1a88c2c2e546b4bece94aff",null,0,240,false]],[["28c9de2d9d85b93b7260eefdc04b7b14c75851d0125f06dc9fac0add89b5e61e",null,0,250,false],["27f82f5b3e3b2d20d34b2c48c4a01c1cc409702c33d135fb66e9651d285dfade",null,0,251,true]]],"300/14/1":[[["2f72eadb08dc3953906e223d7c6349ab59d88766aa777d0fa4393dee2f0c0d3f",null,0,269,false],["706065b6cb071b3d9a4954260c1e9bcf93992605921cc35144d1e2be9107c268",null,0,262,false]],[["41270b03b120b74193b32c12af1d85bb40b97ae31bbd910642801f3d4391bf25",null,0,258,false],["24e7b958ab743e46f6d259aa4392367b954cefba2d0a21e1200cff258753d8bb",1344,93,264,false]]],"450/14/0":[[["0c7302ec99636c63affeeb7752959a1edc883d3e5844db6c184fe12ef394afad",1472,271,656,false],["06abd42057fee5fa922ae2b4870e2448f1f0510f8b53ee4ce46e0b477e014656",1472,271,656,false]],[["e1cdea22869a0d2f9d3ae94c3abf3aa7a0e0723285d7d054a2544bca2a89f9bf",9024,98,668,false],["b3c7f4f5e8ef96a5fb75183e56a2425f62f6eed3c10322d94d888710680e48fd",null,0,662,true]]],"450/14/1":[[["b61597f61610ae036c4a7f52e5120a6cf377af2ee49fe5ed1fd3d87b16fe141e",2176,107,726,false],["94c68edaed58472b9ef2904491eb8cba9d33949cc05a91f4e8769dd9f4909e5d",2176,107,726,false]],[["6a0b7cd08aab3e863918288277464b65fa00ee0e9d4a52e7ed7b23f65e24c03e",2176,117,710,false],["9bc6e82bca015db355a8739f071634e8de130c0dbefdabc84ad42c6e4b0c07b7",null,0,710,true]]],"450/2/0":[[["cd2aae1304efb85eceefa4ade458c1319181b3ed41aeebc6afe4468c90a99fa6",2304,233,404,false],["8d8332301020bd9c4801618228307688d718b9f5ca4a469d671539dabfbf8a97",2304,101,402,false]],[["d38dc3e55520cd0ab853e2891d7b3aed583c76aec07d794415879bbc1d54c13e",null,0,402,false],["bfeff0c2b3e11b02264a2a3162658dc957db4da61a2ef0e2e005932b9c321d35",9024,90,409,true]]],"450/2/1":[[["a7ba4e558ddefcb2af3a1c0aa9b33eece332d61be44c6a6e9410e3a477cdfda5",null,0,375,false],["ffb173904b49a08993e97269118f18e29f4a8772e563237596e25f2dc4e1c752",null,0,375,false]],[["17a582ab7c59e4a859cec6bfb75227340de864f1e0d8c72aa08f6854a56e803d",null,0,367,false],["6d202952db8ec2d39e63ed5cf4ba270403a1e3103f0c15c2e86525bdc17e40e1",null,0,362,true]]],"450/5/0":[[["c249c566eab6eb52aba890472c28eef36d165990861e1bd02bc730d103885a85",9088,149,0,false],["634cd7c3754d799e7e441bc9390f78b174a28695688283463b97842be0b3016d",9088,149,0,false]],[["259f395b4847dce527e4d61e0f382ff9281f30110bdfa67422889561f0ee99bd",9088,100,0,false],["43db3e856807c7863aab1d69ba65947262fb6f54ce20c1274e5ddae506ea3870",null,0,0,true]]],"450/5/1":[[["74f7e5d01ae473c53f070cacf322e7b1b0f96a62e71876f1ccf61f49796eb0d9",1600,151,0,false],["bc2e1a77344fecd09cc0bd6156991189b885eb6c2aef969527883233cad631c4",1600,151,1,false]],[["d1073ca6d4501c6c4247f1a014059948490e21f4fe99b8d3a4e1126ace3fe42e",1472,295,0,false],["06331a4a738f060ad250e4333a2654fad6a85e28514ea9c9d5da48ddf3c6e3d9",1600,255,2,true]]],"450/11/0":[[["1e2dad60f63daa719ad4e4d73c606f39652a114d4f8ad533abb75d9c022f2e66",2032,213,496,false],["cd64ae66cc78cce3b20bc2c46b576ac90621d696a06d6eeb3d04d1749d1da6b0",2032,213,496,false]],[["fd598d43b915d3f25b100ea2eee2a43d573d8d085c44f76a41325edf2f8aad37",1696,192,511,false],["8f8f52fec2caf1b9301974f79a6ffaef8592753091e5929725c633fb5ed7dc6d",1472,139,506,true]]],"450/11/1":[[["5d11ce3297da5f5795ba7a362cc83489ab3c6bcadb05b566e688ba27c7189494",1472,149,535,false],["a3f2743c2cfbcc6e2527b9ec4ace07211e21ce526caadc73c71accc18451f822",1472,149,535,false]],[["e7df38be7141e2ce3c3d9314efeb1afb304d1187d459f010ac2fc0d560b5241e",null,0,532,false],["4ac9071a739874ec9cd36aa7ff87607c72b9696841ec356f8ce9d77f3e37c9f8",9024,149,538,true]]]};
const candidate=process.argv[7]==="head-lane";
assert.ok(candidate||process.argv[7]==="frozen");
const archive={"300/8/0/frozen":{"hash":"a9f5a28e339b95c8113f89b0121e58f501e42d0ea17247ee24db219060fc4cdd","edge":[10304,278],"lake":{"water":2,"span":2,"depth":1,"stood":11,"failedTicks":24863,"dryTicks":0},"stats":{"grassCells":7,"seedsIncludingBed":0,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[]},"300/8/1/frozen":{"hash":"ce2275c9ad63bf1dedd5498003c0d3b72db8b7545815575b246d6d05308452e3","edge":[8768,182],"lake":{"water":0,"span":0,"depth":0,"stood":0,"failedTicks":28161,"dryTicks":516},"stats":{"grassCells":6,"seedsIncludingBed":1,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[{"born":{"tick":19472,"p":54753,"x":182,"y":153,"route":"founder seed head"},"birthStamp":17,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null}]},"300/8/0/head-lane":{"hash":"a9f5a28e339b95c8113f89b0121e58f501e42d0ea17247ee24db219060fc4cdd","edge":[10304,278],"lake":{"water":2,"span":2,"depth":1,"stood":11,"failedTicks":24863,"dryTicks":0},"stats":{"grassCells":7,"seedsIncludingBed":0,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[]},"300/8/1/head-lane":{"hash":"ce2275c9ad63bf1dedd5498003c0d3b72db8b7545815575b246d6d05308452e3","edge":[8768,182],"lake":{"water":0,"span":0,"depth":0,"stood":0,"failedTicks":28161,"dryTicks":516},"stats":{"grassCells":6,"seedsIncludingBed":1,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[{"born":{"tick":19472,"p":54753,"x":182,"y":153,"route":"founder seed head"},"birthStamp":17,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null}]},"300/5/0/frozen":{"hash":"941d9249d851ffd7b6f330dd0fd9499da382b6da11dd2dc0cd4296260ab85d07","edge":[null,0],"lake":{"water":0,"span":0,"depth":0,"stood":0,"failedTicks":28161,"dryTicks":27463},"stats":{"grassCells":6,"seedsIncludingBed":1,"fungus":0,"mites":1,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[{"born":{"tick":19376,"p":43972,"x":146,"y":172,"route":"founder seed head"},"birthStamp":17,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null}]},"300/5/1/frozen":{"hash":"3f271cdf1b7d8edb7449065afc9c81be3cce15e1475245a0378e21ffc88f76bc","edge":[20672,100],"lake":{"water":0,"span":0,"depth":0,"stood":0,"failedTicks":28161,"dryTicks":27578},"stats":{"grassCells":7,"seedsIncludingBed":0,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[]},"300/5/0/head-lane":{"hash":"941d9249d851ffd7b6f330dd0fd9499da382b6da11dd2dc0cd4296260ab85d07","edge":[null,0],"lake":{"water":0,"span":0,"depth":0,"stood":0,"failedTicks":28161,"dryTicks":27463},"stats":{"grassCells":6,"seedsIncludingBed":1,"fungus":0,"mites":1,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[{"born":{"tick":19376,"p":43972,"x":146,"y":172,"route":"founder seed head"},"birthStamp":17,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null}]},"300/5/1/head-lane":{"hash":"3f271cdf1b7d8edb7449065afc9c81be3cce15e1475245a0378e21ffc88f76bc","edge":[20672,100],"lake":{"water":0,"span":0,"depth":0,"stood":0,"failedTicks":28161,"dryTicks":27578},"stats":{"grassCells":7,"seedsIncludingBed":0,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[]},"300/11/0/frozen":{"hash":"852a2e88640da385c4e6ec2a38d70b23d467ecc89881f17d06a55d9e7b8530da","edge":[21056,92],"lake":{"water":197,"span":49,"depth":5,"stood":198,"failedTicks":0,"dryTicks":0},"stats":{"grassCells":7,"seedsIncludingBed":0,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[]},"300/11/1/frozen":{"hash":"d360983e80c5ac68b9196a58b44ef37c63b77daec1b2ced5114c21e1e60fa59d","edge":[20992,92],"lake":{"water":217,"span":50,"depth":5,"stood":218,"failedTicks":0,"dryTicks":0},"stats":{"grassCells":6,"seedsIncludingBed":1,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[{"born":{"tick":19216,"p":35572,"x":118,"y":172,"route":"founder seed head"},"birthStamp":17,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null}]},"300/11/0/head-lane":{"hash":"852a2e88640da385c4e6ec2a38d70b23d467ecc89881f17d06a55d9e7b8530da","edge":[21056,92],"lake":{"water":197,"span":49,"depth":5,"stood":198,"failedTicks":0,"dryTicks":0},"stats":{"grassCells":7,"seedsIncludingBed":0,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[]},"300/11/1/head-lane":{"hash":"d360983e80c5ac68b9196a58b44ef37c63b77daec1b2ced5114c21e1e60fa59d","edge":[20992,92],"lake":{"water":217,"span":50,"depth":5,"stood":218,"failedTicks":0,"dryTicks":0},"stats":{"grassCells":6,"seedsIncludingBed":1,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[{"born":{"tick":19216,"p":35572,"x":118,"y":172,"route":"founder seed head"},"birthStamp":17,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null}]},"300/2/0/frozen":{"hash":"bb46503cdc8e2b183386c9d1e7c586bc8203b6d6661c7b27649c2a5213f8027f","edge":[1408,178],"lake":{"water":64,"span":35,"depth":2,"stood":126,"failedTicks":2139,"dryTicks":0},"stats":{"grassCells":7,"seedsIncludingBed":0,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[]},"300/2/1/frozen":{"hash":"e3deba1e0c5b17cc7607b227372be9c8b179c864cc2bd3173a2fe1b95dd7f829","edge":[10688,93],"lake":{"water":76,"span":47,"depth":2,"stood":115,"failedTicks":3721,"dryTicks":0},"stats":{"grassCells":6,"seedsIncludingBed":1,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[{"born":{"tick":19248,"p":48761,"x":162,"y":161,"route":"founder seed head"},"birthStamp":17,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null}]},"300/2/0/head-lane":{"hash":"bb46503cdc8e2b183386c9d1e7c586bc8203b6d6661c7b27649c2a5213f8027f","edge":[1408,178],"lake":{"water":64,"span":35,"depth":2,"stood":126,"failedTicks":2139,"dryTicks":0},"stats":{"grassCells":7,"seedsIncludingBed":0,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[]},"300/2/1/head-lane":{"hash":"e3deba1e0c5b17cc7607b227372be9c8b179c864cc2bd3173a2fe1b95dd7f829","edge":[10688,93],"lake":{"water":76,"span":47,"depth":2,"stood":115,"failedTicks":3721,"dryTicks":0},"stats":{"grassCells":6,"seedsIncludingBed":1,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[{"born":{"tick":19248,"p":48761,"x":162,"y":161,"route":"founder seed head"},"birthStamp":17,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null}]},"450/5/0/frozen":{"hash":"35226d01835f6c61bacc0c11b4ab53f3555733a4f64ba1ceb80650d1bc4cb728","edge":[18992,39],"lake":{"water":0,"span":0,"depth":0,"stood":0,"failedTicks":28161,"dryTicks":27378},"stats":{"grassCells":5,"seedsIncludingBed":2,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[{"born":{"tick":10248,"p":98812,"x":219,"y":262,"route":"founder seed head"},"birthStamp":9,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null},{"born":{"tick":19568,"p":98365,"x":218,"y":265,"route":"founder seed head"},"birthStamp":17,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null}]},"450/5/1/frozen":{"hash":"63396c91d57ca5a4db53779d85badf0430b4a922e2f939ac1028ad4dfea06550","edge":[1600,255],"lake":{"water":0,"span":0,"depth":0,"stood":0,"failedTicks":28161,"dryTicks":27379},"stats":{"grassCells":6,"seedsIncludingBed":1,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[{"born":{"tick":19856,"p":103762,"x":230,"y":262,"route":"founder seed head"},"birthStamp":17,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null}]},"450/5/0/head-lane":{"hash":"615de81113dbe7bf05af3f994a9914d602256ac66a2d23c422c7d01420cf5f39","edge":[18992,76],"lake":{"water":0,"span":0,"depth":0,"stood":0,"failedTicks":28161,"dryTicks":27414},"stats":{"grassCells":10,"seedsIncludingBed":2,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[{"born":{"tick":10248,"p":98812,"x":219,"y":262,"route":"founder seed head"},"birthStamp":9,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null},{"born":{"tick":19568,"p":97915,"x":217,"y":265,"route":"redirected founder head","headSource":{"x":218,"y":265}},"birthStamp":17,"landed":{"tick":19571,"p":97917,"substrate":22,"displaced":true},"germ":{"tick":19584,"p":97917,"stamp":17,"displaced":true},"established":null,"rootLoss":null,"ended":null}]},"450/5/1/head-lane":{"hash":"63396c91d57ca5a4db53779d85badf0430b4a922e2f939ac1028ad4dfea06550","edge":[1600,255],"lake":{"water":0,"span":0,"depth":0,"stood":0,"failedTicks":28161,"dryTicks":27379},"stats":{"grassCells":6,"seedsIncludingBed":1,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[{"born":{"tick":19856,"p":103762,"x":230,"y":262,"route":"founder seed head"},"birthStamp":17,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null}]},"300/14/0/frozen":{"hash":"a91014fb2e8904ac9a263ab3e5f74241abd298d226ba914fe5eae4c261a75d20","edge":[11264,229],"lake":{"water":226,"span":70,"depth":4,"stood":228,"failedTicks":0,"dryTicks":0},"stats":{"grassCells":0,"seedsIncludingBed":0,"fungus":3,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":false,"lineage":[{"born":{"tick":7872,"p":50575,"x":168,"y":175,"route":"founder seed head"},"birthStamp":7,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":{"tick":10984,"why":"disappearance/possible parking or unresolved transition"}}]},"300/14/1/frozen":{"hash":"18bd5a53c9fd0aa1564417085cdf66783087c688a8545be1f808f6d1077596df","edge":[1344,181],"lake":{"water":244,"span":71,"depth":4,"stood":245,"failedTicks":0,"dryTicks":0},"stats":{"grassCells":0,"seedsIncludingBed":0,"fungus":0,"mites":1,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":false,"lineage":[]},"300/14/0/head-lane":{"hash":"a91014fb2e8904ac9a263ab3e5f74241abd298d226ba914fe5eae4c261a75d20","edge":[11264,229],"lake":{"water":226,"span":70,"depth":4,"stood":228,"failedTicks":0,"dryTicks":0},"stats":{"grassCells":0,"seedsIncludingBed":0,"fungus":3,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":false,"lineage":[{"born":{"tick":7872,"p":50575,"x":168,"y":175,"route":"founder seed head"},"birthStamp":7,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":{"tick":10984,"why":"disappearance/possible parking or unresolved transition"}}]},"300/14/1/head-lane":{"hash":"18bd5a53c9fd0aa1564417085cdf66783087c688a8545be1f808f6d1077596df","edge":[1344,181],"lake":{"water":244,"span":71,"depth":4,"stood":245,"failedTicks":0,"dryTicks":0},"stats":{"grassCells":0,"seedsIncludingBed":0,"fungus":0,"mites":1,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":false,"lineage":[]},"450/2/0/frozen":{"hash":"73e868d7b9e82ae4bf18f238000fa37cb0ddd74523847527c92bb4445f7b1e87","edge":[9024,285],"lake":{"water":379,"span":112,"depth":4,"stood":380,"failedTicks":0,"dryTicks":0},"stats":{"grassCells":6,"seedsIncludingBed":1,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[{"born":{"tick":19280,"p":92943,"x":206,"y":243,"route":"founder seed head"},"birthStamp":17,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null}]},"450/2/1/frozen":{"hash":"f7b8632140aac6b2b2a11365066ee90511a278dc0075384c25c8dd23cc514dda","edge":[null,0],"lake":{"water":314,"span":111,"depth":3,"stood":316,"failedTicks":0,"dryTicks":0},"stats":{"grassCells":6,"seedsIncludingBed":1,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[{"born":{"tick":10056,"p":109593,"x":243,"y":243,"route":"founder seed head"},"birthStamp":9,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null}]},"450/2/0/head-lane":{"hash":"73e868d7b9e82ae4bf18f238000fa37cb0ddd74523847527c92bb4445f7b1e87","edge":[9024,285],"lake":{"water":379,"span":112,"depth":4,"stood":380,"failedTicks":0,"dryTicks":0},"stats":{"grassCells":6,"seedsIncludingBed":1,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[{"born":{"tick":19280,"p":92943,"x":206,"y":243,"route":"founder seed head"},"birthStamp":17,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null}]},"450/2/1/head-lane":{"hash":"f7b8632140aac6b2b2a11365066ee90511a278dc0075384c25c8dd23cc514dda","edge":[null,0],"lake":{"water":314,"span":111,"depth":3,"stood":316,"failedTicks":0,"dryTicks":0},"stats":{"grassCells":6,"seedsIncludingBed":1,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[{"born":{"tick":10056,"p":109593,"x":243,"y":243,"route":"founder seed head"},"birthStamp":9,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null}]},"450/8/0/frozen":{"hash":"37a5b9c4e668c0d67e844dd864b1c77a60551747d9dbef4cd8c2ed8e649b0d78","edge":[11168,184],"lake":{"water":17,"span":17,"depth":1,"stood":46,"failedTicks":18591,"dryTicks":0},"stats":{"grassCells":0,"seedsIncludingBed":0,"fungus":0,"mites":4,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":false,"lineage":[{"born":{"tick":10216,"p":78983,"x":175,"y":233,"route":"founder seed head"},"birthStamp":9,"landed":{"tick":23384,"p":78983,"substrate":23,"displaced":false},"germ":{"tick":23392,"p":78984,"stamp":20,"displaced":true},"established":null,"rootLoss":27464,"ended":null},{"born":{"tick":19536,"p":78536,"x":174,"y":236,"route":"founder seed head"},"birthStamp":17,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":{"tick":22848,"why":"disappearance/possible parking or unresolved transition"}}]},"450/8/1/frozen":{"hash":"e473dbdf82e94aa35dfa91601a3f53c5b9cff71eb12d3a6174dd66fca0b4a7e2","edge":[1408,136],"lake":{"water":10,"span":10,"depth":1,"stood":27,"failedTicks":20459,"dryTicks":0},"stats":{"grassCells":6,"seedsIncludingBed":1,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[{"born":{"tick":19888,"p":123533,"x":274,"y":233,"route":"founder seed head"},"birthStamp":17,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null}]},"450/8/0/head-lane":{"hash":"37a5b9c4e668c0d67e844dd864b1c77a60551747d9dbef4cd8c2ed8e649b0d78","edge":[11168,184],"lake":{"water":17,"span":17,"depth":1,"stood":46,"failedTicks":18591,"dryTicks":0},"stats":{"grassCells":0,"seedsIncludingBed":0,"fungus":0,"mites":4,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":false,"lineage":[{"born":{"tick":10216,"p":78983,"x":175,"y":233,"route":"founder seed head"},"birthStamp":9,"landed":{"tick":23384,"p":78983,"substrate":23,"displaced":false},"germ":{"tick":23392,"p":78984,"stamp":20,"displaced":true},"established":null,"rootLoss":27464,"ended":null},{"born":{"tick":19536,"p":78536,"x":174,"y":236,"route":"founder seed head"},"birthStamp":17,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":{"tick":22848,"why":"disappearance/possible parking or unresolved transition"}}]},"450/8/1/head-lane":{"hash":"e473dbdf82e94aa35dfa91601a3f53c5b9cff71eb12d3a6174dd66fca0b4a7e2","edge":[1408,136],"lake":{"water":10,"span":10,"depth":1,"stood":27,"failedTicks":20459,"dryTicks":0},"stats":{"grassCells":6,"seedsIncludingBed":1,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[{"born":{"tick":19888,"p":123533,"x":274,"y":233,"route":"founder seed head"},"birthStamp":17,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null}]},"450/11/0/frozen":{"hash":"cb84e3bbe2314b0f3f17fe7dac745f75a6e7cc57814adb0091aaaaed7836d97b","edge":[1472,197],"lake":{"water":471,"span":74,"depth":7,"stood":472,"failedTicks":0,"dryTicks":0},"stats":{"grassCells":7,"seedsIncludingBed":0,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[]},"450/11/1/frozen":{"hash":"ae48628ba18ed956febbc397b29e65524fe694de48776eab6f77070371b4e8a7","edge":[9024,149],"lake":{"water":499,"span":75,"depth":8,"stood":500,"failedTicks":0,"dryTicks":0},"stats":{"grassCells":5,"seedsIncludingBed":2,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":1,"treeStem":1,"treeLeaf":1},"roots":true,"lineage":[{"born":{"tick":7808,"p":79464,"x":176,"y":264,"route":"founder seed head"},"birthStamp":7,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null},{"born":{"tick":10216,"p":79017,"x":175,"y":267,"route":"founder seed head"},"birthStamp":9,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null}]},"450/11/0/head-lane":{"hash":"cb84e3bbe2314b0f3f17fe7dac745f75a6e7cc57814adb0091aaaaed7836d97b","edge":[1472,197],"lake":{"water":471,"span":74,"depth":7,"stood":472,"failedTicks":0,"dryTicks":0},"stats":{"grassCells":7,"seedsIncludingBed":0,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[]},"450/11/1/head-lane":{"hash":"ae48628ba18ed956febbc397b29e65524fe694de48776eab6f77070371b4e8a7","edge":[9024,149],"lake":{"water":499,"span":75,"depth":8,"stood":500,"failedTicks":0,"dryTicks":0},"stats":{"grassCells":5,"seedsIncludingBed":2,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":1,"treeStem":1,"treeLeaf":1},"roots":true,"lineage":[{"born":{"tick":7808,"p":79464,"x":176,"y":264,"route":"founder seed head"},"birthStamp":7,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null},{"born":{"tick":10216,"p":79017,"x":175,"y":267,"route":"founder seed head"},"birthStamp":9,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null}]},"450/14/0/frozen":{"hash":"4a3b1a65938776db07fbac3512d1e295eb11fc394dd9016604372a574e824e08","edge":[11648,48],"lake":{"water":615,"span":109,"depth":6,"stood":618,"failedTicks":0,"dryTicks":0},"stats":{"grassCells":6,"seedsIncludingBed":1,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[{"born":{"tick":9992,"p":113216,"x":251,"y":266,"route":"founder seed head"},"birthStamp":9,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null}]},"450/14/1/frozen":{"hash":"20b9755e3486c51a62b246bcc978d16019d551e986bb7f06b4c9be4922e6f433","edge":[null,0],"lake":{"water":690,"span":111,"depth":7,"stood":691,"failedTicks":0,"dryTicks":0},"stats":{"grassCells":6,"seedsIncludingBed":1,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[{"born":{"tick":19344,"p":89366,"x":198,"y":266,"route":"founder seed head"},"birthStamp":17,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null}]},"450/14/0/head-lane":{"hash":"4a3b1a65938776db07fbac3512d1e295eb11fc394dd9016604372a574e824e08","edge":[11648,48],"lake":{"water":615,"span":109,"depth":6,"stood":618,"failedTicks":0,"dryTicks":0},"stats":{"grassCells":6,"seedsIncludingBed":1,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[{"born":{"tick":9992,"p":113216,"x":251,"y":266,"route":"founder seed head"},"birthStamp":9,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null}]},"450/14/1/head-lane":{"hash":"20b9755e3486c51a62b246bcc978d16019d551e986bb7f06b4c9be4922e6f433","edge":[null,0],"lake":{"water":690,"span":111,"depth":7,"stood":691,"failedTicks":0,"dryTicks":0},"stats":{"grassCells":6,"seedsIncludingBed":1,"fungus":0,"mites":0,"predators":0,"treeSeeds":0,"treeRoot":0,"treeStem":0,"treeLeaf":0},"roots":true,"lineage":[{"born":{"tick":19344,"p":89366,"x":198,"y":266,"route":"founder seed head"},"birthStamp":17,"landed":null,"germ":null,"established":null,"rootLoss":null,"ended":null}]}};
const H=28800,START=640,WATER=3,WALL=1,STONE=13,SOIL=22,PLANT=11,SEED=19;
const sample=new Set([0,1,8,32,128,640,1280,2560,4800,7200,8960,9600,14400,19200,24000,H]);
const digest=a=>createHash("sha256").update(a).digest("hex");
const sum=a=>a.reduce((v,x)=>v+x,0),solid=x=>x===WALL||x===STONE||x===SOIL;
const n=Number(process.argv[5]),id=Number(process.argv[6]);
assert.ok([300,450].includes(n)&&ids.includes(id));
const index=(x,y)=>4*(x*n+y),
  minUnits=Math.ceil(n/4),minSpan=Math.ceil(.06*n),minShore=Math.ceil(.01*n);
const manifest=JSON.parse(readFileSync(process.argv[4],"utf8"));assert.equal(manifest.length,20);
const blob=new WebAssembly.Module(readFileSync(process.argv[2])),imports={};
for(const {module,name,kind} of WebAssembly.Module.imports(blob)){
  assert.equal(kind,"function");(imports[module]??={})[name]=()=>{throw Error("unexpected host call "+name)};
}
const w=new WebAssembly.Instance(blob,imports).exports;
const v=(u,k)=>{const [p,l]=w["universe_"+k](u);
  try{return Array.from(new Uint32Array(w.memory.buffer,p,l));}finally{w.__wbindgen_free(p,l*4,4);}
};
function outlines(b,d){
  const columns=[];
  for(let x=d.lo;x<=d.hi;x++){
    let y=d.line;
    while(y<n&&b[index(x,y)]===WATER)y++;
    assert.ok(y>d.line&&y<n-1&&solid(b[index(x,y)]));
    columns.push({x,bed:y,base:index(x,y)});
  }
  return columns;
}
function standing(b,d,columns){
  let total=0,wetCols=0, largest={water:0,span:0,depth:0}, c={water:0,span:0,depth:0};
  let prevTop=-1,prevBottom=-1,prevX=-2;
  for(const {x,bed,base} of columns){
    if(!solid(b[base]))continue; // cannot falsely count a falling column
    let top=bed;
    while(top>d.line&&b[index(x,top-1)]===WATER)top--;
    const h=bed-top;
    if(h===0)continue;
    total+=h;wetCols++;
    if(x!==prevX+1||top>prevBottom||prevTop>bed-1)c={water:0,span:0,depth:0};
    c.water+=h;c.span++;c.depth=Math.max(c.depth,h);
    if(c.water>largest.water||(c.water===largest.water&&(c.span>largest.span||(c.span===largest.span&&c.depth>largest.depth))))largest={...c};
    prevTop=top;prevBottom=bed-1;prevX=x;
  }
  return {total,wetCols,...largest};
}
function shore(b,temp,g,initial){
  const width=Math.ceil(.04*n);
  const banks=[[-width,width-1,g.down.lo],[-width+1,width,g.down.hi]];
  return banks.map(([a,z,c])=>{
    let longest=0,run=0,sites=0,support=0,dry=0;
    for(let x=Math.max(0,c+a);x<=Math.min(n-1,c+z);x++){
      let y=0;while(y<n&&!solid(b[index(x,y)]))y++;
      const p=index(x,y);
      const same=y===initial[x];
      const live=same&&y>0&&y+3<n&&[0,1,2,3].every(k=>b[p+4*k]===SOIL);
      support+=+live;
      const open=live&&b[p-4]===0;dry+=+open;
      const t=temp[x*n+y],air=temp[x*n+y-1];
      const ready=open&&b[p+1]>0&&b[p+2]>0&&t>0&&air>=3&&air<=42;
      if(ready){sites++;run++;longest=Math.max(longest,run);}else run=0;
    }
    return {sites,longest,support,openSites:dry};
  });
}
function run(world,original,layout,site,plannedSite,key,frozenObs,currentObs){
  const {id,g,budget,mirrored}=world,{out}=retainedBalance(n,original,g,mirrored,true);
  const lower=outlines(out,g.down),u=w.universe_new(n,n),checkpoint=[];
  const root=site?index(site.x,site.rootY):null;
  const summary={water:Infinity,span:Infinity,depth:Infinity,stood:Infinity,failedTicks:0,dryTicks:0};
  let firstSide=null,sideTicks=0,shoreCheck=true;
  const f1=site?traceGrass(n,site,candidate):null;
  const targets=frozenObs.lineage.filter(x=>x.born.route==="founder seed head");
  const frames=new Map(), storage={}, lanes=[];
  const points=new Set([0,9600,H]);
  for(const t of currentObs.lineage){
    for(const event of [t.born,t.landed,t.germ,t.ended])if(event)
      for(const k of [-1,0,1])points.add(event.tick+k);
  }
  for(const {born:z} of targets)for(const k of [-1,0,1]){
    const tick=z.tick+k;points.add(tick);
    (frames.get(tick)||frames.set(tick,[]).get(tick)).push({at:z.tick,x:z.x,y:z.y});
  }
  let landed=null,landingSoil=false,firstPocketSoilLoss=null,germinated=null,lostSeed=null,brokenRoot=null,priorRaw=-1,founderAmbiguous=false;
  const firstOtherCells={species:null,tick:null};
  try{
    w.universe_reset(u);w.universe_seed_initial_simulation(u,0x4d415000+id);
    const cell=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),n*n*4);
    const heat=()=>new Int16Array(w.memory.buffer,w.universe_temperatures(u),n*n);
    const birth=()=>new Uint16Array(w.memory.buffer,w.universe_birth_stamps(u),n*n);
    cell().set(out);heat().fill(19);
    const initial=v(u,"ecology_stats");
    const top=Array.from({length:n},(_,x)=>{let y=0;while(y<n&&!solid(out[index(x,y)]))y++;return y;});
    const exactWater=budget.liquid+budget.soilWater;
    if(site){
      const drop=index(site.x,site.releaseY);
      assert.equal(out[drop],0);assert.equal(out[root],0);assert.ok(solid(out[root+4]));
      w.universe_paint(u,site.x,site.releaseY,1,SEED);
      const seeded=cell();
      assert.equal(seeded[drop],SEED);assert.equal(seeded[drop+2]&15,0);
      assert.equal(birth()[drop/4],1);
      const after=v(u,"ecology_stats");
      assert.equal(after[19]-initial[19],1);assert.equal(after[25],initial[25]);assert.equal(after[26]-initial[26],1);
      assert.deepEqual(seeded.subarray(0,drop),out.subarray(0,drop));
      assert.deepEqual(seeded.subarray(drop+4),out.subarray(drop+4));
    }
    for(let tick=0;tick<=H;tick++){
      let b=cell();
      if(frames.has(tick)){
        const temp=heat(), stamp=birth();
        for(const r of frames.get(tick)){
          const own=r.x*n+r.y,p=own*4;
          lanes.push({emission:r.at,tick,x:r.x,y:r.y,head:[...b.slice(p,p+4)],stamp:stamp[own],
            left:lane(n,b,temp,r.x-1,r.y),right:lane(n,b,temp,r.x+1,r.y)});
        }
      }
      if(points.has(tick)){
        const slots=parked(v(u,"shared_bed_checkpoint"),n);
        const visibleBoard=cell();
        let visibleSeeds=0;
        for(let p=0;p<visibleBoard.length;p+=4)visibleSeeds+=Number(visibleBoard[p]===19);
        const genome=v(u,"ecology_stats"), storedSeeds=slots.filter(q=>q.species===19).length;
        assert.equal(visibleSeeds+storedSeeds,genome[19],"shared-bed seed accounting");
        storage[tick]={visibleSeeds,storedSeeds,slots};
        b=cell();
      }
      if(plannedSite&&layout==="pocket"&&b[index(plannedSite.x,plannedSite.bed)]!==SOIL)firstPocketSoilLoss??=tick;
      if(site){
        const here=b[root];
        if(landed===null&&tick>0&&tick<=8&&here===SEED&&birth()[root/4]===1&&solid(b[root+4])){
          landed=tick;landingSoil=b[root+4]===SOIL;
        }
        if(landed!==null&&lostSeed===null&&germinated===null&&tick>landed&&priorRaw===SEED&&here!==SEED){
          if(here===PLANT&&b[root+4]===SOIL){
            const stamps=birth(),stamp=stamps[root/4];
            assert.equal(stamp,Math.floor(tick/1200)+1);
            let nHere=0;
            for(let i=0;i<stamps.length;i++)nHere+=Number(b[i*4]===PLANT&&stamps[i]===stamp);
            germinated={tick,stamp,simultaneousCohort:nHere,x:site.x,y:site.rootY};
            founderAmbiguous=nHere!==1;
          }else lostSeed=tick;
        }
        if(germinated&&!founderAmbiguous&&brokenRoot===null&&(here!==PLANT||birth()[root/4]!==germinated.stamp))brokenRoot=tick;
        priorRaw=here;
        f1.observe(tick,b,birth(),germinated&&!founderAmbiguous?germinated:null);
      }
      let edge=false;
      for(let y=0;y<n;y++)if(b[index(0,y)]===WATER||b[index(n-1,y)]===WATER){edge=true;break}
      if(edge){firstSide??=tick;sideTicks++;}
      const due=sample.has(tick),lake=tick>=START||due?standing(b,g.down,lower):null;
      if(tick>=START){
        summary.water=Math.min(summary.water,lake.water);summary.span=Math.min(summary.span,lake.span);
        summary.depth=Math.min(summary.depth,lake.depth);summary.stood=Math.min(summary.stood,lake.total);
        if(lake.water<minUnits||lake.span<minSpan||lake.depth<3)summary.failedTicks++;
        if(lake.total===0)summary.dryTicks++;
      }
      if(due){
        const shoreNow=shore(b,heat(),g,top);
        if([7200,8960,9600].includes(tick))shoreCheck&&=shoreNow.every(z=>z.longest>=minShore);
        const stats=v(u,"ecology_stats"),ledger=v(u,"ecology_water_ledger");
        assert.equal(sum(ledger),exactWater);assert.equal(stats[25],exactWater);
        if(tick<=9600)assert.equal(stats[26],initial[26]+(site?1:0),"modeled mineral ledger diverged");

        const species={grassCells:stats[11],seedsIncludingBed:stats[19],fungus:stats[18],mites:stats[15],predators:stats[24],
          treeSeeds:stats[27],treeRoot:stats[28],treeStem:stats[29],treeLeaf:stats[30]};
        if(!site&&firstOtherCells.tick===null&&sum(Object.values(species))>0){
          firstOtherCells.tick=tick;firstOtherCells.species=species;
        }
        checkpoint.push({tick,lake,shore:shoreNow,stats:species,water:ledger,mineralDelta:stats[26]-initial[26]-(site?1:0),
          rooted:!!germinated&&!founderAmbiguous&&brokenRoot===null,
          rootSpecies:site?cell()[root]:null,rootStamp:site?birth()[root/4]:null});
      }
      if(tick<H)w.universe_tick(u);
    }
    const hash=digest(cell());assert.equal(w.universe_simulation_ticks(u),H);
    const result={layout,site:site?.side??null,hash,firstSide,sideTicks,full:summary,shoreCheck,landingSoil,firstPocketSoilLoss,
      lakeHydrology:summary.failedTicks===0,landed,germinated,lostSeed,brokenRoot,founderAmbiguous,
      retainedRootAtEnd:!!germinated&&!founderAmbiguous&&brokenRoot===null,f1:f1?.result(H)??null,firstObservedSpontaneousInControl:site?null:firstOtherCells,
      checkpoint};
    assert.deepEqual({hash:result.hash,edge:[firstSide,sideTicks],lake:result.full,stats:result.checkpoint.at(-1).stats,
      roots:result.retainedRootAtEnd,lineage:result.f1.records},currentObs,"observer changed or incorrectly reconstructed prior world");
    assert.equal(lanes.length,targets.length*3);
    const terminal=result.f1.observationalPositions.map(q=>{
      if(!q.active)return q;
      const p=q.last.p,o=cell(),stamp=birth(),i=p*4;
      return {...q,life:stamp[p],kind:o[i],support:o[i+4],attrs:[...o.slice(i,i+4)]};
    });
    result.audit={lanes,storage,terminal};
    return result;
  }finally{w.__wbg_universe_free(u,0);}
}
const output=[];
for(const mirrored of [false,true]){
  const a=plan(n,id,mirrored),{world,summary}=a;
  assert.deepEqual(summary,manifest.find(x=>x.n===n&&x.id===id&&x.mirrored===mirrored));
  assert.equal(summary.eligible,true);
  const key=[n,id,+mirrored].join("/");
  const frozenObs=archive[key+"/frozen"],currentObs=archive[key+"/"+(candidate?"head-lane":"frozen")];
  const seed=run(world,a.pocket,"pocket",summary.site,summary.site,key,frozenObs,currentObs);
  const eventRows=frozenObs.lineage.map(e=>{
    const snapshots=seed.audit.lanes.filter(m=>m.emission===e.born.tick&&m.x===e.born.x&&m.y===e.born.y);
    const t=seed.f1.records.find(q=>q.born.tick===e.born.tick&&(q.born.p===e.born.p||q.born.headSource?.x===e.born.x&&q.born.headSource?.y===e.born.y));
    assert.ok(t,"frozen head event missing in replay");
    const term=seed.audit.terminal.find(q=>q.born.tick===t.born.tick&&q.born.p===t.born.p);
    const slot=t.ended ? Object.fromEntries([-1,0,1].map(k=>[t.ended.tick+k,seed.audit.storage[t.ended.tick+k]?.slots.filter(q=>q.age===t.birthStamp)??[]])):null;
    return {canonical:e.born,trace:t,terminal:term,frames:snapshots,slotEvidenceAtUnresolved:slot,lastTotal:seed.audit.storage[H]};
  });
  console.log("MAP02_LANE_GEOMETRY "+JSON.stringify({n,id,mirrored,direction:world.g.direction,variant:candidate?"head-lane":"frozen",events:eventRows}));
  output.push({n,id,mirrored,direction:world.g.direction,seed});
}
writeFileSync(process.argv[3],JSON.stringify(output)+"\n");
