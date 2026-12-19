// An opt-in development product question, not the earlier injection gate.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync,writeFileSync } from "node:fs";
import { caseBoards,identity } from "./subsurface-fixture.mjs";
import { retainedBalance } from "./parity-split.mjs";
const pins={"300/13/0":[["b640460cdab2946dcc6a7d55fbe31346dd002f7fbd87f201eb2d0fbc8a9d4377","863927d7e75ab4e89b89aceaa6e5058bd1f568c5c1e9dca3f00cf517d3b550bd",null,0],["bcee1a6173b99bdcbcc2620f10b7fefa1a8b3d47a36cdf16ecb36759a4a73200","1e8ccd4f4f11d6fb651f48e577392885df1467659ca08dfd17a9710262d9f5d6",null,0]],"300/13/1":[["a59512dd1355457fa503592badc3a8abc611aa2da6825e5aed848017200deee9","6fb78b9cd44ea8e0874df4d1ac7802eaaedbc83b63580d9fa7e97fb79ec052ea",null,0],["b2a8a0f04ac7ccb5e30a64dd1e68c0333149952b1a5f6a66fb06ce7dadc19879","55e7de81f4a01f2b4c8fa8bde5038fd2b71c28fb9f4c2d3789dd0e7fa2aed72b",null,0]],"300/14/0":[["5532d5899608de9f60591e5c3b456677b26d9fcc7ad33ea3f43c2bd20d6d80a6","0ce7b18dba2beb46579e3848bfc28fca21086ec65e27b65e2dc28e00ba5234c1",null,34],["f0cca7c6a7fe1718669d48b31f5ee927bc59d94870ea19fe82b17a38c7905d62","a9937a63d1d5b383ffe29c2c95cebf870365ec3713c1083234debbb79b487d42",null,245]],"300/14/1":[["fa7fad158b61b57ecb87582d7e2841f37a9f784cf6f2d2c9e3836b5bc30c5845","5252b1a502a42794eafaef1441ef64cb89ad33bea5c69453edd058f79a6839c1",null,55],["1075177fcb588044f4c4d0470e0e5cde2589eaa69a0378cd373742ed8efa030f","ec251b009025d5316027316f2edf806b15d63ce2bb3023d35ab3b25b0814a1b1",null,260]],"300/15/0":[["38efbd3b0616c1081e092f9dd1b761ac9b770c4840365aea63e4d7254dbedee6","95d37db65b733609fc17b656e4beeac9e151840bacb05a9b5922f987830e1246",null,0],["d8e7301c6b4c1cab0f5eefc7f3338fd19bc629150bfda68d13922b096170f9d8","4b9691c484d02c5431ff729ff61b8bfe77b0f7e9610646a3cfa23f67d8665613",null,17]],"300/15/1":[["775c41486776eb827c27054ff732061492267dda34c2f1ab22d24531433dab60","3749c2a981725ec88849317e861ddcc82e484671f4c0de4b0e6019f9e3b1f6a7",null,0],["d8d3d7e842945d28a1eb2eae2fd5dafd016b217eb127210d01423456f77909b5","c745497309a1f27716f91d498e1d460f3a0d6d80904f9315635aeb38dc7a786a",null,23]],"300/16/0":[["4128d7bd1189a55310ac4dc3e2dbd4126d5c6be28e24dbcb1f4a8009c7d45351","e3961d1695ce761e7571c5f95ce2d4926b7c0082b42a966cb5417c09e588906c",null,1],["e0a4e0f701b5799f2e1b1cff6083ce4f521a0575e70c9ad452ae274cbbf9e51b","1a3eda2214d5fbb34c5e5282c17697b7c42ed4021c0fa5826ce1cf2ceab2c139",null,168]],"300/16/1":[["251db62f20ce27db34ab3c661cf7804d0a9cc0d8d888d69a4e636f02c3ba688c","6511dd6e10515a372e5e24aef034ee1559b21d3f847c09b3e42ed4f923b8f370",null,0],["dbdc6dbc50355cbec56bf7c1aa899f40ff11489adc2d062b4afae52c8fb8b9fe","9c1c3b4403860a98879564d9fb925e02ae4b2c9de6c1f73c6a54f7d0469f132b",null,154]],"300/5/0":[["48c02ed511192b9c7175f148f84fd43964613c7a2bf0fce4f41d2a7db1db24fa","530d3b560190c9c55da4650c6c2358e910a3b20e414dc4df1914f4d4e00a4a84",null,0],["3ac20726ce227bfd028f11e39dca80291ab5cea41c7b50b673d8cbf99ce2d547","e83c50214a4ca7171e243b51646799aeda0bf922c6c32bad61f1c6b8b9990f70",null,0]],"300/5/1":[["b4de92aeccd5864367a83988cae1af4cc1e440df5e3b2fb178963a7826bf208d","3c3bf0f10ef1bcffce4bc16a961ec502a013e7cc87040def76d9eb159f294119",null,0],["25b8096c7d16e3b025c6eccd4c72ec0e64e4f9916d49955fcc4d0b591e04a69b","62c85caa854c7a5b818042f12d35a2b9ba9f6fff7ce9bea7d68a2b36ffd83bf8",null,0]],"300/6/0":[["8611d80006a82c24f815a2c9acd36fec735aadd59125875b195dd51b3dd4968b","1b8ea8a89cfb1df7084d422f380423238b16f633469ce71a4e161b6e1a7a22f8",null,0],["e9b29971f49a80d094cdea85589be127b7f3002eed197c6fbe810bba16088456","93a0fed5e94dbeefff8abdc51522ccc08f770f1be7ba7686a66d3cfe7f20681c",null,70]],"300/6/1":[["329ce4ac68b9ac6d9397b1355ab17bcfde7fc6ace65f803b97530c738e1631bf","04e7f13ef2999137fc93aaadc3e1bd55edbdf356abd499aedd5d4224311b2201",null,0],["b69a16897ed6083648da13b328d47624ad347fdf116838d3d9124db1b105167c","3684b9d2802bab5f39e8678bb58db5d4e94cecc4cc224d0c82132e2ff91cf297",null,90]],"300/7/0":[["0218eda01fe0a63ee1e676d1c3136765c4f3f23b78befa282d86df4550809934","74b77a767fa16a23ffaa08e96657b442064e1cb7356ccbf0e57da68e92f270a9",null,127],["35321161c1b93682c45ba081aec1ca46f4b3f3a38188730ee6b81493409c38dd","a205c72fec29f1cf0e7b0ad0626c06c06f8d263d5f3b215cfb9a0d2c5fdae272",null,339]],"300/7/1":[["99b7b6bdb98fd89f525f1176da17ee9767972b096f89272048517a12dc9a54b1","764e3b3b93fed3d8d66f5e21cf6e2137ad3d4fab7d8c35753b0f17b4f4172ca8",null,142],["da5a03f0117a44cd21efd0b068014e6e4d188bef7a51a9fb412ec6c80903644c","553fb03d0a13b6f50a2fbbe56f317c07fa36cf9a8cadc29f5d929438f56eabee",null,362]],"300/8/0":[["ca852379e4dd1a59f8bf100643957cd4b629981fc5fcdacbded233e6ea333438","240809a2134187e9093e748c1ee68acf652f791e03afb93e06efccf6bdeb546b",null,0],["7548fc61b796162fd8e2e4265026de2531a642bfac30d03aa4147934afa70195","185da76e9f0a9d2e0eae14f74b1ae2cb3c89f1031f9919f82cf57b004fc71a33",null,16]],"300/8/1":[["50457ce68600f9fb040c00048410075294e7b3c7ccd95603ba09261b474965ed","2f1724c0739ef9b1f01ea4b65f660036a4588ba38f540bcab16b7451d063492a",null,0],["d219fcdf6b1ec59ff6c7d77013959218dbb3d1681b9f897cd1ecb20cfb032a42","cdafa6fb22a937256f9005a6e8c35708a18a011f1316e8a074accd93ef9ebd19",null,8]],"450/5/0":[["58203755e9d85dfb54fb1bac00b6b90335f1b595cf32c8e633f9233279198264","e4a2766dd55917b3ff9318bf2007d5256f0bde9d37ea06ab8121625aa33c553e",null,0],["fb6a032cc54c0583e899bf419b90063fcf174a45dc3f9b9a67ae06f40189b2fb","5468f0fe871abb5d984ee7d9ba176dbba91eb29b00ad18726732bb3389f44564",null,0]],"450/5/1":[["41e7cf5251f1a3cedb45a443061cec83b9b13535e15bc49edf561e43a35d3306","adffcccbe321d867ddf8c92bdf21c7efec67e6ab4b570a10888b65bd342d6ca3",null,0],["3bc5d8c2c99e50ffa682c7eef7261609e41265c9d879e804693279b9453b22d5","66d498309487727ea7bd9928e481abf0f037798688c8ce6af36e83fdd9738977",null,0]],"450/6/0":[["322d02af4067cbd46c0871fa18aadd45af1b21622ad71ac41fa0a7614ed28fc2","e3ecb9f7cefd522c7651cd76bbf1592fb7ce0c14a22c889611796a6757ad9a14",null,0],["62a2d711d763dfb04451ef7b9958e759bffd88ada1c0e13826c2ad7890e92627","588a85c3ad8ba51b58432e5b0b8508dd16b9a593ccb4dfa3b8a3973d8aad5b01",null,214]],"450/6/1":[["a2a6f0c998c3051346352beee8794a656b74ce98101eb10417b7471c9f43db98","60af61ee9a017b88d83e74272b4126377f4e1dc1f117044c1ed4fe4ea0374daf",null,0],["0f59b7435096a7d2f0f972c89c08b870be83773415858d4b0cf94e9b5ac78090","50b9ede6ba4091b466653e7e8eacbd4ea4bc87798431a2c33932376277593403",null,246]],"450/7/0":[["2608d791ca40eaa2774c681ddb6ee87814ad7d9d274f6b051a096bd60d918558","be35ed0d4c0433c3b34cc10c3a5f4387e4126444a68a2308251195959b616f47",null,228],["312b3c9834be33504a2292f2066badc342f720cca6659b6bf3e5181d65997e01","95daf6f0d947710611a8e74bc9f2d389ea5ad8fdc449d79998a7cdabb27a123b",null,767]],"450/7/1":[["304fe9ee744db23c6b56da595e9c2396027a4f60f09992f2f95d2d77c6c350a1","0ed8d50c6937df936e4bedbf76a0b09c0ed40f1ea8ea8477f9bd5ef737e869af",null,273],["631e69099e146088460b2b74d67bb663b462c906844a0c6dfbf0727e19b61df4","e17969bc0a146f0cae7cfcfac6bd7f113f7352633bdc848626d324b43f2cbe8f",null,814]],"450/8/0":[["8fba7f4d0ef85700bc87e4a7ab3e22c7ac67fa0115e2bb152ff97e38b7d9a50a","c357f8ace59c76d078ef584510219ea96f16f852425e29aa05c7c8d17322658a",null,0],["58158d07859ca4362dedda3ad502239d0cbe6c5d7d36c63657dd1cd59884a666","80c03cb319668df8525339006dbde9acf0fa514b4bf55dc5d6c56979768aafa4",null,55]],"450/8/1":[["992a40c76433bb77ee09f12228b45776d6b5cec4108c9bbf2c0249a2fc91e3f7","39cde5cc334d2fc5f21f936b5bca7890363a1cc011775d80984bd5ee41a54456",null,0],["a39ddfdc96c325954c89a137b06cbf61ba4e059cfd37240eb86e4a72fe57a5bd","01fb755c24fa6dd2e6bba5a6f6cc1db813107eb68ea16d748700e3dc99e615d7",null,33]],"300/9/0":[["02aadbb369dbd955c8ee3826c57fa59b403b969022e516763a8a6ceaeb1a87b6","a5905d37b8fe7970e52a4847dc9278c639d7d9b4383d28520822ca50c7c52f10",null,0],["d01df8a23977fd03e4ac819d4fcd0610d49fb691331ac22ea60122b4d7e843e3","ff37a3e65d8ff228da30b0ecf1d667c51e5edb403a7f8a5f7ba779a7d9bd5ca9",null,71]],"300/9/1":[["b724592640c4adc0676fe7f5b0d9b7d09c45f06bcd8743abf8bd536d0b9de542","72b7e05d28dd96584346cafdeb265a0e9336384bdcfe932e800cfee7045f8d96",null,0],["ca413bf5e4758a8a7cbeaec843cf797bed3a4666f385aa98f28d599c752130b4","480fc6ce337d0e6c013bd49f8141aeba3bc37181552092baa9dd35ea05ca1722",null,58]],"300/10/0":[["8e1af672c497d11bc45ca7590291e4d9a321f4775e322dc37646017061e45e96","8a730a236fdaf49a07002bd5c2f2c67d4bfdba12709f2e9fca91f5bd10db4661",null,25],["d8e88503b52ee9aa3a35acc0f040487bd229ae4a6cede4810c509ab2e8caea78","844cf5c48752325c991d54064e635a63bc422b9d6e2860dee26e1cdeff135777",null,196]],"300/10/1":[["3255b801154040ba20fa993be6df628ce372189e6e5d5fba680ec28d5148c6d6","347198f077084a5799bdf31ed5925dae2a0b2d86c4b9842285693a739de81e34",null,39],["1091d42625f70b92fe4a3718fe4ddbe49500bc07aa3d0bdb3f753eeff297fbb8","3a7bad5a0b5967f0ec338e23fa92ad0c151e614397e1d9eb6074d1af80269f46",null,222]],"300/11/0":[["1b28edc419d67e917a6da8b49642bbadb94b144ed4df23314028fed652e84c19","adff5caa43fa5444708c30bc449233cf8ca78441fffb89a7643aa75424668973",null,45],["38464efebdf0e974509bb7fb3e88257fc590ddb1ea023bf68d09b5b42f9d23bf","29aeae60a05d81f2cefd94a6afe691d2c7b8f258f668149b10498cb6fc7b9759",null,205]],"300/11/1":[["78b0e3dd92b30db0b3004c65acb4540deb240ac11e06aab9a3708c194d642604","f29257ac04057e152dc589cb9c2fccbf76044c286c1b65998be7e87733c80f32",null,68],["8c002d48277868257cb58e74ecc2c9ba02c03d372410ba5281d60b2f0f28d320","3848f6158f2a0581810ad48df51ab98c8f86b5143f9cd1dac8cbecc9591ff7d4",null,226]],"300/12/0":[["fe4082918b1759032936a226ae8b19f3d4afba4b3797124776f2708016b13a1c","d99daa2b80d7c2974e3096d787e476d5dea8d266139e408239369d29b2841bf2",null,0],["6df4ffcf91783ad68f3340bd67ffa1f5cbb8095f67810ef8d457c24ab7587d49","e9f17d3bc9bacd89b35568c2ae5e16852d0e7fc6076a9980182a3d02d093015c",null,63]],"300/12/1":[["4e92d8d52687eb03c3c90c57eb93919a4536000a1852e61c16e118b9c7a84b1e","a2bfdf35b6bc6973eae602889038ee8f1910ca6c77410b69d80ced294ce188d7",null,0],["7dc6caa6792dfa04d5e7c89e6c85fa432f10fd10fa712dc284ef410c69113ea6","5a96ca85beaea03f564502e94bb3a1fd72fd4aa871c14a3af2b11532db8ba14f",null,89]],"300/1/0":[["62cf7142eaead1a3ec56aa5f4d828e6ccdae8b6a19875bfec4713b13cebb536a","277bc05eff0787ea0f0926476e6d7166377649047026b4582ec8beb62b943d38",null,0],["08a55b99ddc891c8c43a8d17260087acfdd17142c64e9a40d78482502b2cb89c","049a6a3315d58c51a5a5c213bb943b33f5c13474ec0c0e3d0811f10d3d11092d",null,0]],"300/1/1":[["eb84a83e9dfd06d7d973e547a70685dbfb80614f80e5c05d9221b597d3824c62","2f40fc099ae46759f490da511bea412c5eeae88731b9d1699e39a7402942ced4",null,0],["ddc8d1cb0994d8521205a872679988ed2469bf025bbe6952caa50cbf89562290","5e3e8802c72438ccde37056f80c0f991c9032714cb088da138feea63e71df579",null,0]],"300/2/0":[["672f87b6aec230b9e5d243d6b37501658a2a12bcb5b6d97a58a8603a85131dc8","59861a0d92b387b9836a866df51fee263f6b72045345fdef37f5eb00faccc8ab",null,0],["4bf57a7dd132615b22a86fd4601e33f38d022823f46f4ae08cefbdc6cd4c55dd","29883fb8f1274a2b8b37b6faed2950c97eaec2d93a6b574d849ee2df32cdc346",null,138]],"300/2/1":[["86fc56438013c659323ccb9bb1ec9c2db0ab43ccee9e1dc55b099267d8bb6a48","587601aed90d8a968a581ae9c3efbf945fc5466d775dc2e9650acbdd81476098",null,0],["026e760c5bce3d8908292de656e8f2dd288da5693e974714f2dd21af469713d4","628558f7375732aef13af49568080d2b354a9bddf7849a9e6b74c1081e25ffbc",null,117]],"300/3/0":[["d0a3c70cc0e6f89c3946665e01ae697682df7370b49500d05f36b30540c8100f","5ba89382a7afe725e5eb8a1ae9d670e1166ad22ab884183c73e502dedb0af10d",null,86],["c9a78a0abc7c779bd0c01e8c8b083bcdd93e69c8385bc02fe98c1d38ab2b9ae7","55b72b39166dfe0c9cfae8bd814bb5c8a4906a49099588455937ff057b5aa032",null,306]],"300/3/1":[["05d25e30849050c25576d7d79703be0757dd0a31ef6112b5b5ec89c9984fd3d2","6010073c51d60a8e62d6c2e1e480764d0b525bbf67ce779050adfd51851f65d6",null,106],["122c8c3ec771846c5bcbe5a511e1da38c9e6f9a645bf2dea18f076920647d48a","3ae910fb8b43af4e28375acdb09f3ffb7cbdca75215d69d17f82f8d222448c2c",null,339]],"300/4/0":[["50d841653cef564c5c5d5faaae10823d2f94812b4cf3461e64d197562c6af9ed","1d1287615f0e074510f6a76d0db48a23557b1224fbf55a3bc0cfce75249cc392",null,60],["5e7ef13699036ae4a099fb8913490938a0dac7c7eefc33e4c688ad02c22d9f29","28b9c8d16dde75da3419442033f4f9f3e055de31c4f283b7ac597dd9d5809f5e",null,282]],"300/4/1":[["5ba6bfdc9d841ed32f5212c701160850a5ea7c9739f72cdaa58158ee07a2bde6","14ba11100c327ceb30114e404a6c95f09d1f022b35fae76bc108b6348385ef5d",null,33],["739376474fe51ee3ac65d87263b1b9e423b4df08f728197db3e0b46e99bf055c","b3a4803cdcae59557c819d4fb5448d1d322a23a12e426a368facebb5c87ef92d",null,258]],"450/9/0":[["6ccce802464795c4149bc11806c47d7c93a9b6ac9645651c6494dc52cea6e29b","bfe5eafc37dcaf29081095ccf3228fbf56532ba5130c6503e0c84bc941969157",null,0],["c0ef176d7cb3bfdb81dd0290142e5845fd199a5d047f4e7719fc689619cd2f88","99ba71743f6737cccdb664a02765ca60e0d1ebc25dd72932ff3332a2086c633a",null,277]],"450/9/1":[["0655c2c5e4f8693809092c7b9a9a473f53944f9d81076d6a0bc822d7dcc26147","cd1e2d92bffef864ef41c1096f8c7c8e8d91b860995d91addfc3ecac71d97615",null,0],["7ed4d72226b5cb0a6b22265247c6bb5c45dd3cf1447a2297f0e0b2f0aedf0b2c","bd10b2f34507341bb6dacbf19f42ded79f54479d47e8915af79c7faf302667a2",null,260]],"450/10/0":[["b35ba5f07d21fd4d96e6e0a4c4ec3f18a1a099577d5195f47aac2260000fec23","5ff19781aca6c5919fdb564bff0c577b3f34c8bd42320d49b19d8b71a6d9d7d4",480,0],["38e273434ee08408057e3656d3987f1e409f7ac9403b8333982e022513cd09af","d60c7fccc5d4b1e13f43f864be44576fa2d7595bbc7d6499f40897af0e0553cf",null,459]],"450/10/1":[["303028bf83f185103f05b64fa189093ad61bccf2b1f8b21eca89593fc4aed30d","77cb486d8a30791aa3319810152a18ac1c179c0752b40f04e0bde4634f43e0d9",null,10],["f89324fed9d22b6588e06196791148e986ff8e54565f215393440c31c8378d35","74bca6c454813595ba4bb55f8100b6446098a59252487a02a799074d4ff83810",null,486]],"450/11/0":[["2ebb202f149a2d760cb816379f2bccd35bcc8429054d07e8c5d8b418cc802c02","ebfcba96edce5d99163ba16bda03e8eca40efb24705bb3beb67456880b3f8adb",null,91],["f0bbf61708e869c5c60dc7172df42e7c2ed8ddbf8242f355cb73dc6ac59c5faf","4e0a732a582a6d5fdc265253078d59952666264b8fb11d996fe086d075e8becb",null,482]],"450/11/1":[["6e41fb27cb7c445e00f33cc034e6c1d3f560068862573f12235aa050ad25f759","ad7f3d0cb4003c9d795d9f82e568d505765bfa47fb8d7b781e191643ec137213",null,120],["726bcf8061af2d7328a28686dc6681775f42d4226b2942c399cdfd84c1bd0b7b","e5be88313d13c0c1ebd13a9ab7176ce9cbae032a40d0735533e1436e85de8817",null,522]],"450/12/0":[["fa92dfa149feaaeab2381276c25a4b55c75642433978df9af289b649d33d6afb","6e711fd85f20cac84fc34da48ea69a8038a886efd7983372f68c7fa6223bb994",null,0],["252ad2cb1ae219fd8d43c8e1281d9cb1fe433e8f588658e39b4c24fa9839c133","a75baef61aa44d014bbd0387c802b715d5bb6b76ba08e33b5d9da9339adab15f",null,204]],"450/12/1":[["5a1e2861dad8d2a73ace2f98983e47bcc48af8978442521be531dc85aaedb7c5","08194229188436ebd40bd5303ba1c5de39fc17e9c38a7b38c55d820afb454453",null,0],["8be6b615b80d33bb90ce2f4866bc283a42af0a57caab28183aa924613b8a0726","0a34476dfca9bcbe911bc79feeba50a736c144c4ec6cbd13c065777a8419394b",null,256]],"450/13/0":[["50ceceb21938d8f1d02fc15e3a6254fb7fced178a7072d00538e8bf4ccb2eac6","fe7b8e85814a884c148b140e2e037d06e13bf27869d00b69d5da4e1ecc8cb12d",null,0],["14741396f8e9272aac58f3c52ecb068daaab7cea5351e60a3be1e17c2b89ab29","8f2218087d37e96d86a4e0e4eaa5418a5b415bf8321625c4f84ee774f3a0e19e",null,0]],"450/13/1":[["bc84bed337837d742d8c4576980152e8bac1c92a2963f91ff9b053fc9bf90488","c6b0298f34466e191b1b966099ccd0582e262c40e8d1345f706896698b54f7fd",null,0],["4182b41723bbe69f1999fac351e071e9df4bef5328a1fb2e0401169833a042d2","5844bbcba4e56defcf5cd326a0a0f0834a06690f28b34050e9d6d56fb3e6ef3d",null,0]],"450/14/0":[["329f7445ebf8d36c055ed09006cd5fdb1b5acd5e0f1afa36d6f62cf7d2e0105c","2115a3039b5932ba1325e7c2115680b5c946d3effd6736d66e04ec80c410b326",null,84],["289fd8c7005cbdd40c8f52b00f2e56c827ba02d56211c152cfc21b74a34286cd","29fe58ab60630aa71f229abbe62eda7a10c2528bb0dd9b9b2f555951983c70ff",null,634]],"450/14/1":[["9ca8101cdd0e3b5d6415d0cfb6e0da8e7e8d8a1222a5910cb46fe4e6d42dc3eb","5dca19c129f861aeb7097bb6cc4a4f2d7aa16af653fe8ae235af587fe2c755fc",null,119],["41cc9e7d2b494b9abd6cf3b5313ad44e97545a32903409abab45cd1e417a4da9","9943a50249fe10605ade80714a14934a1e4c85a509fd79774736e2b1d8272750",null,695]],"450/15/0":[["07d5ab3b59d201f06c691317fd8b94b06435ad7f20c825f2a52537dafe97e399","ac8baaee80353d7485be1d95b4d8322f803f2ced19c9eb38be53cc42bea89ce7",null,0],["c3f80d1926cd3f3c5afe539ed75a9a00b165702f0d0fae556141047c3ea94604","94f5c73408fc73dedf0e699ae11979f1c906bf10a8d3bbdab7d27b7acf643e10",null,64]],"450/15/1":[["8e7b59bbacae735c5354686386dbc3fd5bdcd7c7d850e8dd2e1f01815f7bdba1","bc2be97a3d69d7c81247571a5a53d02eb869c66c7c4a8ee96da3fde91e40d1da",null,0],["be8a443d241bb730fc436ca353827f9537fd55886ad5f2244d30e50c16b7e47e","5b776946758711795ddb393de1c998eeedf49ab9ab6c0fd0a60236bbce8452aa",null,89]],"450/16/0":[["92f39372112427f865c4cabf92de88e4f229655111d4fc87c7a26a99cef89caf","f148c7bd3563013b8766b5afac1576579442d3d179edfbb0de0fec374d97e8f9",null,0],["da258ae1e5dd79e6ab94a3a8bf0be0148daf6c5b11e068dc3617a570b16ebcc4","3fe15a3e49360f935233172e09b7de894a220648e1dc5d5ff9621114a6289419",null,379]],"450/16/1":[["e16001df91cbabe49ab427c9c1ce87ad0dd7419c7cbf892fe720744843ed577c","7bdbd8d1a964dbe02d88d7e47fc10a8f38a967ee2cb9e46fe54a07982a5cc087",null,0],["0f5a490ac0d8c64fc567ec85aa83ce7fb2c50c785962d8416916519b91acb0f5","22e2e6b170a4570f7a04f071adb7af12189781e56a6fbd997c7e7e4aad010338",null,357]],"450/1/0":[["761f993b6366c26e7977a45bd677f8570acb403343695564bb562d9ad4c08076","bfe4543bd131c56351bb11762f774d42c4c2fc1606a5b0efdac86ea6c363ca11",null,0],["e47f8bdba72a57b9708bdcdafec2baaaf872f173205a2631ce39a5ed926c66a2","11a7776edc8494e1d091927468d090211021cb605ea397e490824c3a6ab31b32",null,0]],"450/1/1":[["992c337d8cf66f7d70246e9e76c2f3633fea578462913a4396aba553173449ab","d88bc1ccebd3416cac9ef255f7e1f33f6b72498c2d4d74899559a3aa6b13bd3c",null,0],["affadce2f7ae4c00537310813ff78080cf1cbe83af7090deaa3af3935eb2f1e6","3df2db59c4cba571dfba25a88538e0c30297ad777b4bfb75ebeb3f09fadf5970",null,0]],"450/2/0":[["ce74c3089c10083395cf6cd9af68e0c5c0abdee67d664659e21d7b8325f5e4ed","31d631fe51406de42540e91212a1edd11e2a5c0608aad0a8dd095690fbb53f10",null,0],["a3bfb38c2cf2ad9402be8ef4e127fba214db171002f392f2949b3cbff5dc287c","e4c417d46583f1b431ddba91315af28d9c6a3c2b6a1f47cdf7dc8b4de65ba7fe",null,397]],"450/2/1":[["fbb2d8dc59b83ff431162926f0bff70f701e120db92117b05f057a92f3e6b434","045ad0d4182f5d05ccbe4091c2c766f0e41dfdc6af1b61b5be5aaee8f31e4b59",null,0],["fa5c5cebddd14953c19b4bc69fd526d9410b962aa00c920114d96bec671a950e","73cd712a8df97e4ea44e0ced42eccf32175b277982f456c9f74cabcf51145727",null,355]],"450/3/0":[["fed7210234f692dde3eda51d56756c29877c0f4af1f86e18d858fe48306dc95d","7bba2b01807abfb6a1c1a925aca8de375905d934d862808fc91dd74d60c66346",null,206],["47165b6d48abbc66d30b67c91c81ef3240c3519029d2b90820c6e77f495294ff","0d7e9cb1a2fc26e1531875da4604364fd56d2bf5d778af40710777cb3a4584bf",null,771]],"450/3/1":[["eff93309b6620e6d3104c74d2b8e88886f408eb685904ee436b50618a75bca8b","e631217a2542f73b8857f7c5fc4c4032cb0a6ac83e6f90b9e11cb885ccc767b6",null,240],["6276379a6f145b9390bcf07cbfc4de4565d5f765f889744a6c16c8fb8619c6a4","674498f859d72790fb29f673506e046fe0c9f781dbf73fe277611d2e082cb953",null,818]],"450/4/0":[["b45c531e73c77ac6051ce5a92224658897778aa8b0d2b718fa866f782ed67191","e786ddee13166f4d9845cf454b65ce9bb3a39ec306ad1ce68d56b72222f74004",null,132],["65e16d4290cdb710e35e41f7eb9d7ae22fb5c16652e76892d9c8826ad42528de","4578dbb3d77c04793dcb1ee94eafb357a9b3b0fceacc05175d3584e3dbff20ba",null,741]],"450/4/1":[["4702e4f48d6ed13c5b73ebe9b5d08a6ca7b5185f6da1e1970b11408b34e7e5b1","13c8d7e73b9515f45a120488edaad6ce7c56e9c0ead0833c62e1b56d31aa49cc",null,98],["c138a038a72bfa50b59396a7fa48018f86dcea7d876cac19b589ed396763f00d","2b67ec2f2d749c1ffd9884ee3b360708dd5bfb28112bac1c418bdbb501e98930",null,692]]};
const H=9600, START=640, WATER=3, WALL=1, STONE=13, SOIL=22;
const sample=new Set([0,128,640,1280,2560,4800,7200,8960,9600]);
const windows=[[640,1280],[2400,3200],[4500,5100],[7200,7800],[8960,9600]];
const digest=x=>createHash("sha256").update(x).digest("hex");
const sum=x=>x.reduce((a,b)=>a+b,0);
const solid=x=>x===WALL||x===STONE||x===SOIL;
const blob=new WebAssembly.Module(readFileSync(process.argv[2])),imports={};
for(const {module,name,kind} of WebAssembly.Module.imports(blob)){
  assert.equal(kind,"function");
  (imports[module]??={})[name]=()=>{throw Error("unexpected host call: "+name);};
}
const w=new WebAssembly.Instance(blob,imports).exports;
const manifest=JSON.parse(readFileSync(process.argv[4],"utf8"));
const n=Number(process.argv[5]),begin=Number(process.argv[6]);
assert.ok([300,450].includes(n)&&[1,3,5,7,9,11,13,15].includes(begin));
assert.equal(manifest.length,64);
const v=(u,k)=>{
  const [p,l]=w["universe_"+k](u);
  try{return Array.from(new Uint32Array(w.memory.buffer,p,l));}
  finally{w.__wbindgen_free(p,l*4,4);}
};
const index=(x,y)=>4*(x*n+y), minUnits=Math.ceil(n/4), minSpan=Math.ceil(.06*n), minShore=Math.ceil(.01*n);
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
function liquidRegions(b,g){
  const result={upper:0,lower:0,divide:0,exterior:0};
  const middleL=Math.min(g.up.lo,g.down.lo),middleR=Math.max(g.up.hi,g.down.hi);
  for(let x=0;x<n;x++){
    const region=x>=g.up.lo&&x<=g.up.hi?"upper":x>=g.down.lo&&x<=g.down.hi?"lower":
      x>=middleL&&x<=middleR?"divide":"exterior";
    for(let y=0;y<n;y++)result[region]+=Number(b[index(x,y)]===WATER);
  }
  return result;
}
function run(pair,input,which,pin){
  const {g,id,mirrored,budget}=pair;
  const {out}=retainedBalance(n,input,g,mirrored,true);assert.equal(digest(out),pin[0]);
  const topProfile=Array.from({length:n},(_,x)=>{
    let y=0;while(y<n&&!solid(out[index(x,y)]))y++;
    assert.ok(y<n);return y;
  });
  const upper=outlines(out,g.up),lower=outlines(out,g.down), u=w.universe_new(n,n);
  const minima=()=>({water:Infinity,span:Infinity,depth:Infinity,stood:Infinity,failedTicks:0,dryTicks:0}),
    full=minima(), perWindow=windows.map(minima), checkpoints=[];
  let firstSide=null,sideTicks=0,shoreCheck=true,breakAt=null;
  const wet=(s,m,tick)=>{
    m.water=Math.min(m.water,s.water);m.span=Math.min(m.span,s.span);
    m.depth=Math.min(m.depth,s.depth);m.stood=Math.min(m.stood,s.total);
    if(s.water<minUnits||s.span<minSpan||s.depth<3){m.failedTicks++;breakAt??=tick}
    if(s.total===0)m.dryTicks++;
  };
  try{
    w.universe_reset(u);
    w.universe_seed_initial_simulation(u,0x4d415000+id);
    const b=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),n*n*4);
    const t=()=>new Int16Array(w.memory.buffer,w.universe_temperatures(u),n*n);
    b().set(out);t().fill(19);
    const exactTotal=budget.liquid+budget.soilWater;
    for(let tick=0;tick<=H;tick++){
      const board=b();
      let contact=false;
      for(let y=0;y<n;y++)if(board[index(0,y)]===WATER||board[index(n-1,y)]===WATER){contact=true;break}
      if(contact){firstSide??=tick;sideTicks++;}
      const pass=tick>=START||sample.has(tick), metric=pass?standing(board,g.down,lower):null;
      if(tick>=START){
        wet(metric,full,tick);
        windows.forEach(([a,z],k)=>{if(tick>=a&&tick<=z)wet(metric,perWindow[k],tick)});
      }
      if(tick===640){
        assert.deepEqual([digest(board),firstSide,metric.total],pin.slice(1),"T640 replay changed previous no-pulse arm");
      }
      if(sample.has(tick)){
        const other=standing(board,g.up,upper),regions=liquidRegions(board,g);
        const flora=shore(board,t(),g,topProfile);
        if([7200,8960,9600].includes(tick))shoreCheck&&=flora.every(z=>z.longest>=minShore);
        const ledger=v(u,"ecology_water_ledger");assert.equal(ledger.length,8);
        assert.equal(sum(ledger),exactTotal,"long-run water not conserved");
        assert.equal(sum(regions?Object.values(regions):[]),ledger[0],"liquid regions miscounted");
        assert.equal(v(u,"ecology_stats")[25],exactTotal);
        checkpoints.push({tick,lower:metric,upper:other,regions,shore:flora,ledger});
      }
      if(tick<H)w.universe_tick(u);
    }
    assert.equal(w.universe_simulation_ticks(u),H);
    return {which,hash:digest(b()),full,perWindow,checkpoints,sideTicks,firstSide,breakAt,shoreCheck,
      lakeHydrology:full.failedTicks===0,lakeAndPlantableShore:full.failedTicks===0&&shoreCheck,
      lakeShoreAndNoRawEdge:full.failedTicks===0&&shoreCheck&&firstSide===null};
  }finally{w.__wbg_universe_free(u,0);}
}
const results=[],excluded=[];
for(const id of [begin,begin+1])for(const mirrored of [false,true]){
  const record=manifest.find(r=>r.n===n&&r.id===id&&r.mirrored===mirrored);assert.ok(record);
  if(record.status!=="eligible"){
    excluded.push(record);
    console.log("MAP02_LAKE_EXCLUSION "+JSON.stringify(record));continue;
  }
  const b=caseBoards(n,id,mirrored),id0=[n,id,+mirrored].join("/");
  assert.deepEqual(identity(b),record);
  const arms=[["capOnly",b.source],["subsoil",b.lower.candidate]].map(([tag,board],i)=>{
    const r=run(b,board,tag,pins[id0][i]);
    if([1,7].includes(id))assert.deepEqual(run(b,board,tag,pins[id0][i]),r,"long pilot rerun changed");
    return r;
  });
  const row={n,id,mirrored,direction:b.g.direction,waterline:b.g.down.line,
    thresholds:{minUnits,minSpan,minShore},arms};
  results.push(row);console.log("MAP02_LAKE_PAIR "+JSON.stringify(row));
}
assert.equal(excluded.length+results.length,4);
writeFileSync(process.argv[3],JSON.stringify({windows,results,excluded})+"\n");
